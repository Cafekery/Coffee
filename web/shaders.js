const header = `#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;
`;

const scene = direction => `${header}
const int QUAD = 1, SHADOW = 2, TEXT = 3, IMAGE = 4, MASK = 5, BACKDROP = 6;
uniform sampler2D records;
uniform vec2 viewport;
uniform float scale;

flat ${direction} int row;
flat ${direction} ivec4 mode; // kind, corner curve, image flags, soft clip bits
flat ${direction} vec4 box, radii, color, a, b;
flat ${direction} vec4 clipBox, clipRadii;
flat ${direction} float sigma;

vec4 field(int column) {
    return texelFetch(records, ivec2(column, row), 0);
}

// Round both edges independently, ties toward zero (gpu::round_px).
vec4 snap(vec4 xywh) {
    vec4 r = vec4(xywh.xy, xywh.xy + xywh.zw) * scale;
    return sign(r) * ceil(abs(r) - 0.5);
}
`;

export const vertex = `${scene("out")}
uniform int first;

// CSS scales all four radii by the same factor until no two overlap.
vec4 fitRadii(vec4 r, vec4 bounds) {
    r = max(r, 0.0);
    vec2 size = max(bounds.zw - bounds.xy, 0.0);
    vec2 sums = vec2(max(r.x + r.y, r.z + r.w), max(r.x + r.w, r.y + r.z));
    vec2 f = size / max(sums, vec2(1e-6));
    return r * min(1.0, min(f.x, f.y));
}

void main() {
    row = first + gl_InstanceID;
    vec4 head = field(0);
    mode = ivec4(int(head.x), int(head.z), int(head.w), 0);
    vec4 bounds = field(1);
    box = snap(bounds);
    radii = field(2) * scale;
    color = field(3);
    a = field(4);
    b = field(5);
    float margin = 0.0;
    sigma = 0.0;
    if (mode.x == QUAD) {
        // Border widths round to the nearest pixel, at least one if nonzero.
        a = mix(vec4(0.0), max(floor(a * scale + 0.5), 1.0), greaterThan(a, vec4(0.0)));
    } else if (mode.x == SHADOW) {
        // Keep the moved/spread caster fractional. Its cutout is the original
        // snapped box, inset a pixel so the AA edge still has a shadow.
        vec4 shadow = a;
        a = box + vec4(1.0, 1.0, -1.0, -1.0);
        b = fitRadii(radii - 1.0, a);
        vec2 origin = bounds.xy + shadow.xy - shadow.w;
        vec2 size = bounds.zw + 2.0 * shadow.w;
        box = vec4(origin, origin + size) * scale;
        radii = mix(vec4(0.0), radii + shadow.w * scale, greaterThan(radii, vec4(0.0)));
        sigma = max(shadow.z * 0.5 * scale, 0.0);
        margin = ceil(3.0 * sigma) + 1.0;
        if (any(lessThanEqual(size, vec2(0.0)))) margin = 0.0;
    }
    radii = fitRadii(radii, box);

    vec4 clip = snap(field(6));
    vec4 rounded = field(7);
    clipBox = snap(rounded);
    clipRadii = fitRadii(field(8) * scale, clipBox);
    if (any(notEqual(rounded, vec4(0.0)))) {
        clip.xy = max(clip.xy, clipBox.xy);
        clip.zw = min(clip.zw, clipBox.zw);
        if (any(greaterThan(clipRadii, vec4(0.0)))) mode.w |= 1;
    }
    if (any(greaterThan(field(23), vec4(0.0)))) mode.w |= 2;
    if (any(greaterThan(field(26), vec4(0.0)))) mode.w |= 4;

    vec2 lo = max(box.xy - margin, clip.xy);
    vec2 hi = max(lo, min(box.zw + margin, clip.zw));
    vec2 p = vec2((gl_VertexID & 1) == 0 ? lo.x : hi.x,
                  (gl_VertexID & 2) == 0 ? lo.y : hi.y);
    gl_Position = vec4(p / viewport * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
}
`;

export const fragment = `${scene("in")}
uniform sampler2D picture;
uniform vec4 blurRegion; // origin in window pixels and valid size in reduced pixels
uniform float blurScale;
out vec4 result;

// The premultiplied colour c at opacity a. A negative one adds light
// (Color::plus_lighter): with no alpha the blend keeps all of what's there.
vec4 atOpacity(vec4 c, float a) {
    return vec4(c.rgb * abs(a), c.a * max(a, 0.0));
}

vec4 premul(vec4 c) {
    return atOpacity(vec4(c.rgb, 1.0), c.a);
}

float corner(vec2 p, vec4 r, vec4 corners) {
    vec2 mid = (r.xy + r.zw) * 0.5;
    return p.y < mid.y ? (p.x < mid.x ? corners.x : corners.y)
                       : (p.x < mid.x ? corners.w : corners.z);
}

// path.rs CONTINUOUS_K and CONTINUOUS_EDGE. The three cubics' reach is
// limited independently along each edge, and their controls move with it.
const float REACH = 1.5286648;
vec2 controls(float reach) {
    return mix(vec2(0.96, 0.82), vec2(1.0884932, 0.8684069), (reach - 1.0) / (REACH - 1.0));
}

float continuousDistance(vec2 p, vec2 reach) {
    vec2 v = controls(reach.y), h = controls(reach.x);
    vec2 knee = vec2(0.074911, 0.631494), bend = vec2(0.16905956, 0.3728239);
    vec2 cp[10] = vec2[10](vec2(0, reach.y), vec2(0, v.x), vec2(0, v.y),
                            knee, bend, bend.yx, knee.yx,
                            vec2(h.y, 0), vec2(h.x, 0), vec2(reach.x, 0));
    vec2 prev = cp[0];
    float best = 1e18;
    // Include the last point: a pill can reach the exact centre column.
    bool inside = p.x >= reach.x && p.y >= 0.0;
    for (int c = 0; c < 9; c += 3) {
        for (int k = 1; k <= 10; ++k) {
            float t = float(k) / 10.0, u = 1.0 - t;
            vec2 end = u*u*u*cp[c] + 3.0*u*u*t*cp[c+1] + 3.0*u*t*t*cp[c+2] + t*t*t*cp[c+3];
            vec2 d = end - prev, q = p - prev;
            vec2 delta = q - d * clamp(dot(q, d) / dot(d, d), 0.0, 1.0);
            best = min(best, dot(delta, delta));
            if (p.x >= prev.x && p.x < end.x) inside = q.y * d.x >= q.x * d.y;
            prev = end;
        }
    }
    return (inside ? -1.0 : 1.0) * sqrt(best);
}

// Signed distance, negative inside. Circular inner corners may be elliptical
// when the adjoining sides of a border have different widths.
float boxDistance(vec2 p, vec4 r, vec2 rad, int curve) {
    vec2 halfSize = (r.zw - r.xy) * 0.5;
    vec2 e = abs(p - (r.xy + r.zw) * 0.5) - halfSize;
    if (curve != 0) rad = vec2(min(rad.x, rad.y));
    vec2 reach = curve == 0 ? vec2(1.0) : min(vec2(REACH), halfSize / max(rad, vec2(1e-6)));
    vec2 q = e + reach * rad;
    if (q.x <= 0.0 || q.y <= 0.0) return max(e.x, e.y);
    if (rad.x <= 0.0 || rad.y <= 0.0) return length(max(e, 0.0));
    if (curve != 0) return continuousDistance(-e / rad.x, reach) * rad.x;
    vec2 n = q / rad;
    float k = length(n);
    return k * (k - 1.0) / length(n / rad);
}

// Circular and layer edges take a one-pixel slope ramp. Continuous edges
// take the exact area of the pixel cut by the tangent to the curve.
float coverage(vec2 p, vec4 r, vec2 rad, int curve) {
    float d = boxDistance(p, r, rad, curve);
    vec2 g = abs(vec2(dFdx(d), dFdy(d)));
    if (curve != 1) {
        float slope = g.x + g.y;
        return clamp(0.5 - d / (slope > 1.5 ? 1.0 : max(slope, 1.0)), 0.0, 1.0);
    }
    g /= max(length(g), 1e-4);
    float hi = max(g.x, g.y), lo = min(g.x, g.y), w = (hi + lo) * 0.5;
    if (abs(d) >= w) return d < 0.0 ? 1.0 : 0.0;
    if (abs(d) <= (hi - lo) * 0.5) return 0.5 - d / hi;
    float tip = (w - abs(d)) * (w - abs(d)) / (2.0 * hi * lo);
    return d < 0.0 ? 1.0 - tip : tip;
}

// gradient.rs: angles clockwise from up, centre as fractions of the box.
float positionAt(vec2 p, vec4 shape) {
    vec4 bounds = field(10) * scale;
    vec2 size = bounds.zw, q = p - bounds.xy;
    if (shape.x == 1.0) {
        float angle = radians(shape.y);
        vec2 axis = vec2(sin(angle), -cos(angle));
        float len = dot(abs(size), abs(axis));
        return len > 1e-6 ? dot(q - 0.5 * size, axis) / len + 0.5 : 0.0;
    }
    vec2 center = shape.zw * size;
    vec2 offset = q - center;
    if (shape.x == 2.0) {
        vec2 r = 1.41421356 * max(center, size - center);
        return length(offset / max(r, vec2(1e-6)));
    }
    float turn = offset.y == 0.0 ? sign(offset.x) * 0.25 : atan(offset.x, -offset.y) / 6.28318531;
    return fract(turn - shape.y / 360.0);
}

vec4 fillColor(vec2 p) {
    vec4 shape = field(11);
    if (shape.x == 0.0) return premul(color);
    float t = positionAt(p, shape);
    vec4 stops = field(12);
    float from = stops.x;
    if (t < from) return premul(field(14));
    // Padded stops repeat the last colour. Strict comparison makes equal
    // positions a hard stop. Interpolate straight RGBA before premultiplying.
    for (int i = 1; i < 8; ++i) {
        if (i == 4) stops = field(13);
        float to = stops[i % 4];
        if (t < to) return premul(mix(field(13+i), field(14+i), (t - from) / (to - from)));
        from = to;
    }
    return premul(field(21));
}

vec4 quadColor(vec2 p, float radius) {
    vec4 bg = fillColor(p);
    if (b.a == 0.0 || all(equal(a, vec4(0.0)))) return bg;
    vec4 inner = box + vec4(a.wx, -a.yz);
    vec2 widths = mix(a.yz, a.wx, lessThan(p, (box.xy + box.zw) * 0.5));
    vec2 ir = max(vec2(radius) - widths, 0.0);
    float inside = any(lessThanEqual(inner.zw, inner.xy)) ? 0.0 : coverage(p, inner, ir, mode.y);
    vec4 border = premul(b) * (1.0 - inside);
    return border + bg * (1.0 - border.a);
}

vec2 erf2(vec2 x) {
    vec2 v = abs(x);
    vec2 y = 1.0 + (0.278393 + (0.230389 + 0.078108 * v * v) * v) * v;
    y *= y;
    return sign(x) * (1.0 - 1.0 / (y * y));
}

// Integrate each horizontal slice analytically and sample six slices across
// the part of the vertical Gaussian that intersects the casting shape.
vec4 shadowColor(vec2 p, float radius) {
    float hole = coverage(p, a, vec2(corner(p, a, b)), mode.y);
    float alpha = 0.0;
    if (sigma < 0.25) {
        alpha = coverage(p, box, vec2(radius), mode.y);
    } else if (hole < 1.0) {
        vec2 halfSize = (box.zw - box.xy) * 0.5;
        vec2 pt = p - (box.xy + box.zw) * 0.5;
        vec2 range = clamp(vec2(-3.0, 3.0) * sigma, pt.y - halfSize.y, pt.y + halfSize.y);
        float dy = (range.y - range.x) / 6.0;
        float y = range.x + dy * 0.5;
        for (int k = 0; k < 6; ++k) {
            float d = min(halfSize.y - radius - abs(pt.y - y), 0.0);
            float x = halfSize.x - radius + sqrt(max(radius * radius - d * d, 0.0));
            vec2 v = erf2((pt.x + vec2(-x, x)) * (0.70710678 / sigma));
            float weight = exp(-(y * y) / (2.0 * sigma * sigma)) / (2.50662827 * sigma);
            alpha += 0.5 * (v.y - v.x) * weight * dy;
            y += dy;
        }
    }
    return premul(color) * (alpha * (1.0 - hole));
}

vec4 imageColor(vec2 f) {
    vec2 uv = a.xy + f * a.zw;
    if ((mode.z & 4) != 0) {
        // Even at a magnified or flipped crop, sample only its own texels.
        vec2 inset = min(0.5 / vec2(textureSize(picture, 0)), abs(a.zw) * 0.5);
        uv = clamp(uv, min(a.xy, a.xy + a.zw) + inset, max(a.xy, a.xy + a.zw) - inset);
    }
    vec4 c = textureLod(picture, uv, 0.0);
    if ((mode.z & 2) != 0) return premul(color) * c.a;
    if ((mode.z & 1) != 0) c.rgb = vec3(dot(c.rgb, vec3(0.2126, 0.7152, 0.0722)));
    return atOpacity(c, color.a);
}

vec4 textColor(vec2 p, vec2 f) {
    // The run's atlas rect is in texels. Unscaled runs read exact texels;
    // a zoomed run cannot bleed into the next one on the page.
    vec4 ink;
    if (all(equal(a.zw, box.zw - box.xy))) {
        ink = texelFetch(picture, ivec2(a.xy + (p - box.xy)), 0);
    } else {
        vec2 xy = a.xy + clamp(f * a.zw, vec2(0.5), a.zw - 0.5);
        ink = textureLod(picture, xy / vec2(textureSize(picture, 0)), 0.0);
    }
    // Canvas shapes the entire run, so a white mask and colour glyphs can
    // share a line. A premultiplied white texel has rgb == alpha.
    bool white = all(lessThanEqual(abs(ink.rgb - ink.aaa), vec3(0.5 / 255.0)));
    return white ? premul(color) * ink.a : atOpacity(ink, color.a);
}

float fade(vec2 p, int column) {
    vec4 r = snap(field(column));
    vec4 lengths = field(column + 1) * scale;
    vec4 strength = field(column + 2);
    vec4 d = vec4(p.y - r.y, r.z - p.x, r.w - p.y, p.x - r.x);
    vec4 ramp = smoothstep(vec4(0.0), max(lengths, vec4(1e-6)), d);
    vec4 v = mix(vec4(1.0), 1.0 - strength * (1.0 - ramp), greaterThan(lengths, vec4(0.0)));
    return v.x * v.y * v.z * v.w;
}

void main() {
    vec2 p = vec2(gl_FragCoord.x, viewport.y - gl_FragCoord.y);
    vec2 f = (p - box.xy) / (box.zw - box.xy);
    float radius = corner(p, box, radii);
    vec4 c;
    if (mode.x == SHADOW) {
        c = shadowColor(p, radius);
    } else if (mode.x == TEXT) {
        c = textColor(p, f);
    } else if (mode.x == MASK) {
        c = fillColor(p) * textureLod(picture, f, 0.0).a;
    } else {
        if (mode.x == QUAD) {
            c = quadColor(p, radius);
        } else if (mode.x == BACKDROP) {
            vec2 t = clamp((p - blurRegion.xy) * blurScale, vec2(0.5), blurRegion.zw - 0.5);
            c = textureLod(picture, t / vec2(textureSize(picture, 0)), 0.0);
        } else {
            c = imageColor(f);
        }
        if (any(greaterThan(radii, vec4(0.0)))) c *= coverage(p, box, vec2(radius), mode.y);
    }
    if ((mode.w & 1) != 0) {
        float r = corner(p, clipBox, clipRadii);
        c *= coverage(p, clipBox, vec2(r), int(field(9).x));
    }
    if ((mode.w & 2) != 0) c *= fade(p, 22);
    if ((mode.w & 4) != 0) c *= fade(p, 25);
    result = c;
}
`;

export const blurVertex = `${header}
void main() {
    vec2 corner = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}
`;

export const blurFragment = `${header}
uniform sampler2D picture;
uniform vec2 size;
uniform bool flipY;
uniform vec2 axis;
uniform float sigma;
out vec4 result;

vec4 readPixel(vec2 p) {
    if (flipY) p.y = size.y - p.y;
    vec2 uv = clamp(p, vec2(0.5), size - 0.5) / vec2(textureSize(picture, 0));
    return textureLod(picture, uv, 0.0);
}

void main() {
    vec2 p = gl_FragCoord.xy;
    if (sigma == 0.0) {
        // At the midpoint of four texels, bilinear filtering is a 2x2 box.
        result = readPixel(2.0 * p);
        return;
    }
    vec4 sum = readPixel(p);
    float weight = 1.0;
    int radius = int(ceil(3.0 * sigma));
    for (int i = 1; i <= radius; ++i) {
        float k = float(i);
        float w = exp(-(k * k) / (2.0 * sigma * sigma));
        sum += w * (readPixel(p + k * axis) + readPixel(p - k * axis));
        weight += 2.0 * w;
    }
    result = sum / weight;
}
`;
