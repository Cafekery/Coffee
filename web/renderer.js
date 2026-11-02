import { vertex, fragment, blurVertex, blurFragment } from "./shaders.js";

const STRIDE = 112, COLUMNS = STRIDE / 4;
const TEXT = 3, IMAGE = 4, MASK = 5, BACKDROP = 6;

function program(gl, name, vs, fs, uniforms) {
    const id = gl.createProgram();
    if (!id) throw new Error(`Coffee: could not create the ${name} program`);
    function attach(type, stage, source) {
        const shader = gl.createShader(type);
        if (!shader) throw new Error(`Coffee: could not create the ${name} ${stage} shader`);
        try {
            gl.shaderSource(shader, source);
            gl.compileShader(shader);
            if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
                throw new Error(`Coffee ${name} ${stage} shader: ${gl.getShaderInfoLog(shader)}`);
            }
            gl.attachShader(id, shader);
        } finally {
            gl.deleteShader(shader);
        }
    }
    try {
        attach(gl.VERTEX_SHADER, "vertex", vs);
        attach(gl.FRAGMENT_SHADER, "fragment", fs);
        gl.linkProgram(id);
        if (!gl.getProgramParameter(id, gl.LINK_STATUS)) {
            throw new Error(`Coffee ${name} link: ${gl.getProgramInfoLog(id)}`);
        }
        const pipeline = { id };
        for (const key of uniforms) pipeline[key] = gl.getUniformLocation(id, key);
        gl.useProgram(id);
        gl.uniform1i(gl.getUniformLocation(id, "picture"), 1);
        return pipeline;
    } catch (error) {
        gl.deleteProgram(id);
        throw error;
    }
}

function texture(gl, filter) {
    const id = gl.createTexture();
    if (!id) throw new Error("Coffee: could not create a WebGL texture");
    gl.bindTexture(gl.TEXTURE_2D, id);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return id;
}

function pixel(value, scale) {
    const p = Math.fround(Math.fround(value) * scale);
    return Math.sign(p) * Math.ceil(Math.abs(p) - 0.5);
}

/** Draw Coffee's ordered scene into the canvas, rebuilding GPU state on reset. */
export function makeRenderer(h) {
    const { gl, stats, signal } = h;
    const pages = new Map();
    const bindings = [];
    const targets = [];
    let scene, blur, table, data, limit;
    let targetWidth = 0, targetHeight = 0, frame = 0;
    let width, height;

    function destroy() {
        if (!gl.isContextLost()) {
            gl.useProgram(null);
            if (scene) gl.deleteProgram(scene.id);
            if (blur) gl.deleteProgram(blur.id);
            if (table) gl.deleteTexture(table);
            for (const page of pages.values()) gl.deleteTexture(page.id);
            for (const target of targets) {
                gl.deleteFramebuffer(target.fbo);
                gl.deleteTexture(target.id);
            }
        }
        scene = blur = table = data = null;
        pages.clear();
        bindings.length = targets.length = 0;
        targetWidth = targetHeight = 0;
    }

    function reset() {
        if (scene) destroy();
        if (signal.aborted || gl.isContextLost()) return;
        try {
            scene = program(gl, "scene", vertex, fragment,
                ["records", "first", "viewport", "scale", "blurRegion", "blurScale"]);
            gl.uniform1i(scene.records, 0);
            blur = program(gl, "blur", blurVertex, blurFragment, ["size", "flipY", "axis", "sigma"]);
            limit = gl.getParameter(gl.MAX_TEXTURE_SIZE);
            gl.activeTexture(gl.TEXTURE0);
            table = texture(gl, gl.NEAREST);
            data = new Float32Array(0);
            gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
            gl.disable(gl.DEPTH_TEST);
            gl.disable(gl.CULL_FACE);
            gl.disable(gl.SCISSOR_TEST);
            gl.enable(gl.BLEND);
            gl.blendEquation(gl.FUNC_ADD);
            gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
            gl.clearColor(0, 0, 0, 0);
        } catch (error) {
            destroy();
            throw error;
        }
    }

    function upload(item) {
        const { source, version } = item;
        let page = pages.get(source);
        if (!page) {
            page = { id: texture(gl, gl.LINEAR), version: null };
            pages.set(source, page);
        }
        const sameSize = page.width === source.width && page.height === source.height;
        if (!sameSize || page.version !== version) {
            gl.bindTexture(gl.TEXTURE_2D, page.id);
            const dirty = item.consumeDirty?.();
            if (sameSize && dirty) {
                const { x, y, w, h } = dirty;
                try {
                    gl.pixelStorei(gl.UNPACK_SKIP_PIXELS, x);
                    gl.pixelStorei(gl.UNPACK_SKIP_ROWS, y);
                    gl.texSubImage2D(gl.TEXTURE_2D, 0, x, y, w, h, gl.RGBA, gl.UNSIGNED_BYTE, source);
                } finally {
                    gl.pixelStorei(gl.UNPACK_SKIP_PIXELS, 0);
                    gl.pixelStorei(gl.UNPACK_SKIP_ROWS, 0);
                }
            } else {
                gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, source);
                page.width = source.width;
                page.height = source.height;
            }
            page.version = version;
        }
        page.used = frame;
        return page.id;
    }

    function prepare(commands) {
        const rows = commands.length / STRIDE;
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, table);
        if (data.length < commands.length) {
            const capacity = Math.min(limit, 2 ** Math.ceil(Math.log2(rows)));
            data = new Float32Array(capacity * STRIDE);
            gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, COLUMNS, capacity, 0, gl.RGBA, gl.FLOAT, null);
        }
        data.set(commands);
        gl.activeTexture(gl.TEXTURE1);
        gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
        try {
            for (let row = 0; row < rows; ++row) {
                const i = row * STRIDE, kind = data[i], id = data[i + 1];
                bindings[row] = null;
                if (kind !== TEXT && kind !== IMAGE && kind !== MASK) continue;
                const item = kind === TEXT ? h.text.get(id) : h.images.get(id);
                if (!item) {
                    data[i] = 0;
                    continue;
                }
                if (kind === TEXT) {
                    data[i + 4] += item.left;
                    data[i + 5] += item.top;
                    data[i + 6] = item.width;
                    data[i + 7] = item.height;
                    data[i + 16] = item.x;
                    data[i + 17] = item.y;
                    data[i + 18] = item.w;
                    data[i + 19] = item.h;
                }
                bindings[row] = upload(item);
            }
        } finally {
            gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
        }
        gl.activeTexture(gl.TEXTURE0);
        gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, COLUMNS, rows, gl.RGBA, gl.FLOAT, data);
        gl.activeTexture(gl.TEXTURE1);
    }

    function draw(first, end, picture) {
        if (first === end) return;
        gl.bindTexture(gl.TEXTURE_2D, picture ?? table);
        gl.uniform1i(scene.first, first);
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, end - first);
        stats.draws++;
        stats.instances += end - first;
    }

    function reserveTargets(w, h) {
        if (w <= targetWidth && h <= targetHeight) return;
        w = Math.max(w, targetWidth);
        h = Math.max(h, targetHeight);
        for (let i = 0; i < 2; ++i) {
            const target = targets[i] ??= { id: texture(gl, gl.LINEAR), fbo: gl.createFramebuffer() };
            if (!target.fbo) throw new Error("Coffee: could not create the blur framebuffer");
            gl.bindTexture(gl.TEXTURE_2D, target.id);
            gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
            gl.bindFramebuffer(gl.FRAMEBUFFER, target.fbo);
            gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, target.id, 0);
            const status = gl.checkFramebufferStatus(gl.FRAMEBUFFER);
            if (status !== gl.FRAMEBUFFER_COMPLETE && !gl.isContextLost()) {
                throw new Error(`Coffee: incomplete blur framebuffer (${status}) at ${w}x${h}`);
            }
        }
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        targetWidth = w;
        targetHeight = h;
    }

    function backdrop(row, scale) {
        const i = row * STRIDE, sigma = data[i + 16] * scale;
        if (sigma < 0.5) return;
        let x0 = 0, y0 = 0, x1 = width, y1 = height;
        for (const offset of [4, 24, 28]) {
            const j = i + offset, x = data[j], y = data[j + 1], w = data[j + 2], h = data[j + 3];
            if (offset === 28 && !x && !y && !w && !h) continue;
            x0 = Math.max(x0, pixel(x, scale));
            y0 = Math.max(y0, pixel(y, scale));
            x1 = Math.min(x1, pixel(x + w, scale));
            y1 = Math.min(y1, pixel(y + h, scale));
        }
        if (x1 <= x0 || y1 <= y0) return;

        let factor = 1;
        while (factor < limit && sigma >= 4 * factor) factor *= 2;
        const margin = Math.ceil(3 * sigma);
        x0 = Math.floor(Math.max(0, x0 - margin) / factor) * factor;
        y0 = Math.floor(Math.max(0, y0 - margin) / factor) * factor;
        let w = Math.min(width, x1 + margin) - x0, h = Math.min(height, y1 + margin) - y0;
        reserveTargets(w, h);
        gl.bindTexture(gl.TEXTURE_2D, targets[0].id);
        gl.copyTexSubImage2D(gl.TEXTURE_2D, 0, 0, 0, x0, height - y0 - h, w, h);
        gl.disable(gl.BLEND);
        gl.useProgram(blur.id);
        gl.uniform1i(blur.flipY, 1);
        let src = 0;
        function pass(dx, dy, deviation) {
            gl.bindFramebuffer(gl.FRAMEBUFFER, targets[1 - src].fbo);
            gl.bindTexture(gl.TEXTURE_2D, targets[src].id);
            gl.uniform2f(blur.size, w, h);
            gl.uniform2f(blur.axis, dx, dy);
            gl.uniform1f(blur.sigma, deviation);
            if (deviation === 0) {
                w = Math.ceil(w / 2);
                h = Math.ceil(h / 2);
            }
            gl.viewport(0, 0, w, h);
            gl.drawArrays(gl.TRIANGLES, 0, 3);
            stats.draws++;
            gl.uniform1i(blur.flipY, 0);
            src = 1 - src;
        }
        for (let d = 1; d < factor; d *= 2) pass(0, 0, 0);
        const reduced = factor === 1 ? sigma : Math.sqrt(Math.min(16, (sigma / factor) ** 2) - 0.25);
        pass(1, 0, reduced);
        pass(0, 1, reduced);

        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.viewport(0, 0, width, height);
        gl.enable(gl.BLEND);
        gl.useProgram(scene.id);
        gl.uniform4f(scene.blurRegion, x0, y0, w, h);
        gl.uniform1f(scene.blurScale, 1 / factor);
        draw(row, row + 1, targets[src].id);
    }

    function batches(rows, scale) {
        let first = 0, picture = null;
        for (let row = 0; row < rows; ++row) {
            const kind = data[row * STRIDE], next = bindings[row];
            bindings[row] = null;
            if (kind === BACKDROP || kind === 0) {
                draw(first, row, picture);
                if (kind === BACKDROP) backdrop(row, scale);
                first = row + 1;
                picture = null;
            } else if (next) {
                if (picture && next !== picture) {
                    draw(first, row, picture);
                    first = row;
                }
                picture = next;
            }
        }
        draw(first, rows, picture);
    }

    function present(ptr, count, scale) {
        stats.draws = stats.instances = 0;
        if (!scene || gl.isContextLost()) return;
        if (count % STRIDE || !Number.isFinite(scale) || scale <= 0) {
            throw new Error(`Coffee present: expected ${STRIDE}-float records and positive scale; got ${count}, ${scale}`);
        }
        frame++;
        width = gl.drawingBufferWidth;
        height = gl.drawingBufferHeight;
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.viewport(0, 0, width, height);
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.useProgram(scene.id);
        gl.uniform2f(scene.viewport, width, height);
        gl.uniform1f(scene.scale, scale);
        const commands = h.floats(ptr, count);
        for (let i = 0; i < count; i += limit * STRIDE) {
            const chunk = commands.subarray(i, i + limit * STRIDE);
            prepare(chunk);
            batches(chunk.length / STRIDE, scale);
        }
        for (const [source, page] of pages) {
            if (page.used !== frame) {
                gl.deleteTexture(page.id);
                pages.delete(source);
            }
        }
    }

    reset();
    h.imports.present = present;
    h.canvas.addEventListener("webglcontextlost", destroy, { signal });
    signal.addEventListener("abort", destroy, { once: true });
    return { reset, destroy };
}
