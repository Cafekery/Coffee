//! Barista's palette, its procedural artwork, and the handful of shapes every screen builds from.

use coffee::*;

/// The colours of one appearance, picked once per render from `cx.is_dark()`.
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub card: Color,
    pub fill: Color,
    pub text: Color,
    pub dim: Color,
    pub line: Color,
    pub accent: Color,
    pub danger: Color,
    pub good: Color,
}

/// The colours of the dark appearance or the light one.
pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg: rgb(0x000000),
            card: rgb(0x1c1c1e),
            fill: rgb(0x2c2c2e),
            text: rgb(0xf5f5f7),
            dim: rgb(0x98989f),
            line: rgba(0xffffff1a),
            accent: rgb(0x0a84ff),
            danger: rgb(0xff453a),
            good: rgb(0x30d158),
        }
    } else {
        Palette {
            bg: rgb(0xf2f2f7),
            card: rgb(0xffffff),
            fill: rgb(0xe9e9ee),
            text: rgb(0x101014),
            dim: rgb(0x6e6e76),
            line: rgba(0x00000012),
            accent: rgb(0x007aff),
            danger: rgb(0xd70015),
            good: rgb(0x248a3d),
        }
    }
}

/// A colour from hue (0..1), saturation and value.
pub fn hsv(h: f32, s: f32, v: f32) -> Color {
    let h = h.rem_euclid(1.0) * 6.0;
    let i = h.floor();
    let f = h - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    let (r, g, b) = match i as u32 % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    Color { r, g, b, a: 1.0 }
}

/// The procedural artwork behind a story or a card: three stops of one hue, never the same twice.
pub fn art(hue: f32, dark: bool) -> Gradient {
    let (top, mid, low) = if dark {
        (0.74, 0.56, 0.42)
    } else {
        (0.92, 0.78, 0.62)
    };
    Gradient::linear(
        118.0 + hue * 120.0,
        &[
            (0.0, hsv(hue, 0.66, top)),
            (0.52, hsv(hue + 0.07, 0.7, mid)),
            (1.0, hsv(hue + 0.15, 0.78, low)),
        ],
    )
}

/// Hard stripes of alternating black and white: something with an edge for a Liquid Glass lens to bend,
/// where a glass over a flat colour refracts nothing at all.
pub fn paint_stripes(c: &mut Canvas, b: Rect) {
    let step = (b.w / 9.0).max(6.0);
    let mut x = b.x;
    let mut i = 0;
    while x < b.x + b.w {
        let ink = if i % 2 == 0 {
            rgb(0x0b0b10)
        } else {
            rgb(0xf7f7ff)
        };
        c.rect(Rect::new(x, b.y, step.min(b.x + b.w - x), b.h), ink);
        x += step;
        i += 1;
    }
}

/// A titled card of the lab's scroll: `section(p, "NATIVE · SWITCHES", body)`.
pub fn section(p: &Palette, title: &str, body: Node) -> Node {
    col()
        .gap(10)
        .p(14)
        .rounded(20)
        .bg(p.card)
        .border(1, p.line)
        .child(text(title).size(10).weight(680).color(p.dim).tracking(0.9))
        .child(body)
}

/// A pill or circle of real Liquid Glass: the system's own glass view fills it, `content` sits in
/// normal flow so the node keeps its size, and the glass draws under it in the window's second Metal
/// layer. The caller keeps its own key, accessible id, label and click.
pub fn glass_button(content: Node) -> Node {
    stack()
        .rounded_full()
        .child(native::glass(999).absolute().inset(0))
        .child(content.above_native())
}

/// One labelled row of a section: the label on the left, the control on the right.
pub fn control_row(p: &Palette, label: &str, control: Node) -> Node {
    row()
        .gap(12)
        .items_center()
        .child(text(label).size(14).color(p.text).grow())
        .child(control)
}

/// A small pill button with its own key.
pub fn small_button(p: &Palette, label: &str, key: &str) -> Node {
    button(text(label).size(12).weight(660).color(p.accent))
        .key(key)
        .ax_id(key)
        .label(label)
        .px(12)
        .h(34)
        .rounded_full()
        .bg(p.accent.alpha(0.14))
}

/// One value of the `#lab-status` line, with whitespace and quotes turned into `_`.
pub fn token(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c.is_whitespace() || c == '"' || c == '\n' {
                '_'
            } else {
                c
            }
        })
        .collect()
}

/// A number with `places` decimals: `fixed(0.625, 2)` is `0.63`.
pub fn fixed(value: f32, places: usize) -> String {
    let scale = 10f64.powi(places as i32);
    let rounded = (f64::from(value) * scale).round() / scale;
    format!("{:.*}", places, rounded)
}
