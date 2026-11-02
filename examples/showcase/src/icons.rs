//! Spectrum's mark and its controls, drawn in Coffee rather than relying on an icon font.

use coffee::*;
use std::f32::consts::TAU;

pub fn mark() -> Node {
    canvas(|c, b| {
        let mut waves = Path::new();
        for y in [1.0, 9.5, 18.0] {
            let p = |x, dy| pt(b.x + x, b.y + y + dy);
            waves
                .move_to(p(1.0, 5.5))
                .cubic_to(p(11.0, -6.0), p(19.0, 12.0), p(31.0, 0.0))
                .line_to(p(31.0, 6.0))
                .cubic_to(p(19.0, 18.0), p(11.0, 0.0), p(1.0, 11.5))
                .close();
        }
        c.fill(&waves, Color::BLACK);
    })
    .w(32)
    .h(32)
}

fn outline(c: &mut Canvas, path: &Path, color: Color) {
    c.stroke_with(
        path,
        &Stroke::new(1.8).cap(Cap::Round).join(Join::Round),
        color,
    );
}

pub fn search() -> Node {
    canvas(|c, b| {
        let mut path = Path::new();
        path.arc(pt(b.x + 8.0, b.y + 8.0), 6.0, 0.0, TAU)
            .close()
            .move_to(pt(b.x + 12.3, b.y + 12.3))
            .line_to(pt(b.x + 17.0, b.y + 17.0));
        outline(c, &path, rgb(0x767982));
    })
    .w(19)
    .h(19)
}

pub fn star(favorite: bool) -> Node {
    canvas(move |c, b| {
        let mut path = Path::new();
        path.move_to(pt(b.x + 11.0, b.y + 1.0));
        for i in 1..10 {
            let a = i as f32 * TAU / 10.0;
            let r = if i % 2 == 0 { 10.5 } else { 5.6 };
            path.line_to(pt(b.x + 11.0 + a.sin() * r, b.y + 11.5 - a.cos() * r));
        }
        path.close();
        if favorite {
            c.fill(&path, super::BLUE);
        }
        outline(c, &path, if favorite { super::BLUE } else { super::INK });
    })
    .w(22)
    .h(22)
}

pub fn bookmark() -> Node {
    canvas(|c, b| {
        let p = |x, y| pt(b.x + x, b.y + y);
        let mut path = Path::new();
        path.move_to(p(3.0, 17.0))
            .line_to(p(3.0, 4.0))
            .quad_to(p(3.0, 1.5), p(5.5, 1.5))
            .line_to(p(12.5, 1.5))
            .quad_to(p(15.0, 1.5), p(15.0, 4.0))
            .line_to(p(15.0, 17.0))
            .line_to(p(9.0, 13.0))
            .close();
        outline(c, &path, Color::WHITE);
    })
    .w(18)
    .h(19)
}

pub fn shuffle() -> Node {
    canvas(|c, b| {
        let p = |x, y| pt(b.x + x, b.y + y);
        let mut path = Path::new();
        path.move_to(p(1.5, 5.0))
            .cubic_to(p(11.0, 5.0), p(8.0, 16.0), p(17.0, 16.0))
            .line_to(p(19.0, 16.0))
            .move_to(p(1.5, 16.0))
            .quad_to(p(4.8, 16.0), p(7.0, 13.5))
            .move_to(p(12.0, 7.0))
            .quad_to(p(14.0, 5.0), p(17.0, 5.0))
            .line_to(p(19.0, 5.0));
        for y in [5.0, 16.0] {
            path.move_to(p(16.0, y - 3.0))
                .line_to(p(19.0, y))
                .line_to(p(16.0, y + 3.0));
        }
        outline(c, &path, super::INK);
    })
    .w(21)
    .h(21)
}
