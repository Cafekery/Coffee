//! What a design canvas draws with: vector paths, tinted PDF icons, tiles of pixels you made, gradients,
//! scroll containers with overlay scroll bars.
//! `DRAWING_HIDDEN=1 cargo run -p drawing` runs it with no Dock icon and opens the window off screen, for `coffee shot`.
//! `DRAWING_WIDE=1` opens it with a wide-gamut layer (`Window::wide_gamut`), so P3 colours show at full strength.

use coffee::*;

/// A 24 pt vector icon, drawn at any size and in any colour.
static ICON: &[u8] = include_bytes!("../icon.pdf");

struct Board {
    /// A picture made by the app, drawn in parts.
    picture: Pixels,
    /// P3 red, green and blue as 24 x 24 pixel swatches, 2x, to set beside sRGB's.
    wide: Pixels,
}

/// Swatches of pure Display-P3 red, green and blue: more saturated than sRGB's, so converted to sRGB they clip to it.
fn make_wide() -> Pixels {
    let mut px = Vec::new();
    for _ in 0..24 {
        for x in 0..72 {
            px.extend_from_slice(&match x / 24 { 0 => [0, 0, 255, 255], 1 => [0, 255, 0, 255], _ => [255, 0, 0, 255] });
        }
    }
    Pixels::p3(72, 24, 2.0, px)
}

/// 256 x 256 pixels at 2x: a colour ramp with a 32 px grid, so scaled tiles show their edges.
fn make_picture() -> Pixels {
    let mut px = Vec::with_capacity(256 * 256 * 4);
    for y in 0..256u32 {
        for x in 0..256u32 {
            let line = x % 32 == 0 || y % 32 == 0;
            let (r, g, b) = if line { (255, 255, 255) } else { (x as u8, y as u8, 255 - (x / 2 + y / 2) as u8) };
            px.extend_from_slice(&[b, g, r, 255]);
        }
    }
    let picture = Pixels::new(256, 256, 2.0, px);
    picture.update(96, 96, 64, 64, &[0, 0, 255, 255].repeat(64 * 64));
    picture
}

impl View for Board {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let (picture, wide) = (self.picture.clone(), self.wide.clone());
        col().size_full().bg(rgb(0x1c1c1e)).child(
            canvas(move |c, b| {
                let ink = rgb(0xffffff);
                let (cx, cy, a) = (b.x + 110.0, b.y + 90.0, 0.4f32);
                let corner = |dx: f32, dy: f32| pt(cx + dx * a.cos() - dy * a.sin(), cy + dx * a.sin() + dy * a.cos());
                let mut rotated = Path::new();
                rotated.move_to(corner(-70.0, -40.0)).line_to(corner(70.0, -40.0)).line_to(corner(70.0, 40.0)).line_to(corner(-70.0, 40.0)).close();
                c.fill(&rotated, rgba(0x0a84ff33));
                c.stroke(&rotated, 1, rgb(0x0a84ff));
                let (p0, c1, c2, p1) = (pt(b.x + 230.0, b.y + 150.0), pt(b.x + 270.0, b.y + 20.0), pt(b.x + 380.0, b.y + 190.0), pt(b.x + 430.0, b.y + 60.0));
                let mut curve = Path::new();
                curve.move_to(p0).cubic_to(c1, c2, p1);
                c.stroke_with(&curve, &Stroke::new(1.5).cap(Cap::Round), ink);
                let mut handles = Path::new();
                handles.move_to(p0).line_to(c1).move_to(p1).line_to(c2);
                c.stroke_with(&handles, &Stroke::new(1).dash(&[4.0, 3.0], 0.0), rgb(0x8e8e93));
                for p in [p0, c1, c2, p1] {
                    c.circle(p, 3.0, ink);
                }
                let mut hair = Path::new();
                hair.move_to(pt(b.x + 20.3, b.y + 210.4)).line_to(pt(b.x + 200.3, b.y + 210.4));
                hair.move_to(pt(b.x + 20.6, b.y + 220.0)).line_to(pt(b.x + 20.6, b.y + 280.0));
                hair.move_to(pt(b.x + 40.0, b.y + 220.0)).line_to(pt(b.x + 200.0, b.y + 280.0));
                c.stroke(&hair, 1, ink);
                let mut ring = Path::new();
                ring.arc(pt(b.x + 340.0, b.y + 250.0), 40.0, 0.0, std::f32::consts::TAU).close();
                ring.arc(pt(b.x + 340.0, b.y + 250.0), 22.0, 0.0, std::f32::consts::TAU).close();
                c.fill_even_odd(&ring, rgb(0xff9f0a));
                let mut leaf = Path::new();
                leaf.move_to(pt(b.x + 470.0, b.y + 150.0)).quad_to(pt(b.x + 500.0, b.y + 60.0), pt(b.x + 600.0, b.y + 70.0)).quad_to(pt(b.x + 590.0, b.y + 170.0), pt(b.x + 470.0, b.y + 150.0)).close();
                c.fill_gradient(&leaf, &Gradient::linear(135.0, &[(0.0, rgb(0x30d158)), (1.0, rgb(0x0a84ff))]));
                c.rect_gradient(Rect::new(b.x + 470.0, b.y + 20.0, 130.0, 24.0), 12.0, &Gradient::linear(90.0, &[(0.0, rgb(0xff9f0a)), (1.0, rgb(0xff453a).alpha(0.0))]));
                c.image(&wide, Rect::new(0.0, 0.0, 72.0, 24.0), Rect::new(b.x + 400.0, b.y + 300.0, 36.0, 12.0));
                for (i, color) in [rgb(0xff0000), rgb(0x00ff00), rgb(0x0000ff)].into_iter().enumerate() {
                    c.rect(Rect::new(b.x + 400.0 + i as f32 * 12.0, b.y + 316.0, 12.0, 12.0), color);
                }
                for (i, join) in [Join::Miter, Join::Round, Join::Bevel].into_iter().enumerate() {
                    let x = b.x + 440.0 + i as f32 * 70.0;
                    let mut z = Path::new();
                    z.move_to(pt(x, b.y + 270.0)).line_to(pt(x + 18.0, b.y + 220.0)).line_to(pt(x + 36.0, b.y + 270.0));
                    c.stroke_with(&z, &Stroke::new(8).join(join).cap(Cap::Square), rgb(0x30d158));
                }
                let top = b.y + 300.0;
                c.image(&picture, Rect::new(0.0, 0.0, 128.0, 128.0), Rect::new(b.x + 20.0, top, 64.0, 64.0));
                c.image(&picture, Rect::new(128.0, 0.0, 128.0, 128.0), Rect::new(b.x + 100.0, top, 128.0, 128.0));
                c.image_alpha(&picture, Rect::new(0.0, 128.0, 256.0, 128.0), Rect::new(b.x + 244.0, top, 128.0, 64.0), 0.5);
            })
            .grow(),
        )
        .child(
            row()
                .gap(16)
                .px(16)
                .child(
                    stack()
                        .w(120)
                        .h(80)
                        .rounded(6)
                        .clip()
                        .bg_gradient(Gradient::linear(90.0, &[(0.0, Color::WHITE), (1.0, rgb(0x0a84ff))]))
                        .child(col().size_full().bg_gradient(Gradient::linear(180.0, &[(0.0, Color::BLACK.alpha(0.0)), (1.0, Color::BLACK)]))),
                )
                .child(row().w(160).h(14).rounded(7).self_center().bg_gradient(Gradient::linear(
                    90.0,
                    &[(0.0, rgb(0xff0000)), (1.0 / 6.0, rgb(0xffff00)), (2.0 / 6.0, rgb(0x00ff00)), (3.0 / 6.0, rgb(0x00ffff)), (4.0 / 6.0, rgb(0x0000ff)), (5.0 / 6.0, rgb(0xff00ff)), (1.0, rgb(0xff0000))],
                )))
                .child(col().w(80).h(80).rounded_full().circular().bg_gradient(Gradient::radial(&[(0.0, rgb(0xffffff)), (0.5, rgb(0xff9f0a)), (1.0, rgb(0x1c1c1e))])))
                .child(col().w(80).h(80).rounded_full().circular().bg_gradient(Gradient::angular(0.0, &[(0.0, rgb(0xff453a)), (0.5, rgb(0x30d158)), (1.0, rgb(0xff453a))]))),
        )
        .child(
            row()
                .gap(16)
                .p(16)
                .child(
                    col()
                        .key("rows")
                        .w(200)
                        .h(110)
                        .rounded(6)
                        .bg(rgb(0x2c2c2e))
                        .scroll_y()
                        .indicators()
                        .children((0..30).map(|i| text(format!("Row {i}")).px(10).py(3).color(rgb(0xe5e5ea)))),
                )
                .child(
                    col()
                        .key("sheet")
                        .w(200)
                        .h(110)
                        .rounded(6)
                        .bg(rgb(0x2c2c2e))
                        .scroll()
                        .indicators()
                        .child(col().w(500).h(300).bg_gradient(Gradient::linear(135.0, &[(0.0, rgb(0x0a84ff)), (1.0, rgb(0xbf5af2))]))),
                ),
        )
        .child(
            row().gap(16).p(16).items_center().children([rgb(0xffffff), rgb(0x0a84ff), rgb(0xff453a)].into_iter().flat_map(|color| {
                [image(ICON).w(24).h(24).tint(color), image(ICON).w(64).h(64).tint(color)]
            })),
        )
    }
}

coffee::app!(before: || {
    if std::env::var_os("DRAWING_HIDDEN").is_some() {
        coffee::accessory();
    }
}, |cx: &mut Cx| {
    let board = cx.new(Board { picture: make_picture(), wide: make_wide() });
    let mut window = Window::new("Drawing").size(660, 810);
    if std::env::var_os("DRAWING_HIDDEN").is_some() {
        window = window.hidden().activate(false);
    }
    if std::env::var_os("DRAWING_WIDE").is_some() {
        window = window.wide_gamut();
    }
    cx.window(window, board);
});
