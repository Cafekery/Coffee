//! Tab 3: the 120 Hz playground, painted by one canvas from time alone, and its glass HUD.

use crate::theme::{Palette, glass_button, hsv};
use crate::Barista;
use coffee::*;
use std::cell::RefCell;

/// How many particles orbit the playground.
const PARTS: usize = 180;
/// Points in one particle's trail: on the stack, because every particle draws one.
const TRAIL: usize = 9;

thread_local! {
    /// The playground's rings and its wave, kept between frames: a `Path` owns a vector, so a new one
    /// per frame would be an allocation per frame.
    static FIELD_PATH: RefCell<Path> = RefCell::new(Path::new());
}

impl Barista {
    pub fn playground(&self, cx: &mut Cx, p: &Palette, dark: bool, safe: &Insets, t: f32, bar_h: f32) -> Node {
        let pal = *p;
        let energy = self.energy;
        let playing = self.playing;
        col()
            .size_full()
            .key("canvas-tab")
            .ax_id("canvas-tab")
            .label("Canvas playground")
            .bg(p.bg)
            .pt(safe.top)
            .child(
                col()
                    .px(16)
                    .pt(6)
                    .pb(10)
                    .gap(3)
                    .child(
                        text("Canvas")
                            .size(30)
                            .weight(720)
                            .color(p.text)
                            .tracking(-0.5),
                    )
                    .child(
                        text("One canvas, drawn on every frame the display link asks for")
                            .size(12)
                            .color(p.dim),
                    ),
            )
            .child(
                stack()
                    .grow()
                    .px(12)
                    .child(
                        canvas(move |c, b| paint_fields(c, b, t, energy, &pal, dark))
                            .key("perf-canvas")
                            .ax_id("perf-canvas")
                            .size_full(),
                    )
                    .child(self.hud(p, cx, t)),
            )
            .child(
                row()
                    .px(16)
                    .pt(10)
                    .gap(10)
                    .items_center()
                    .pb(bar_h + 16.0)
                    .child(
                        button(
                            text(if playing { "Pause" } else { "Play" })
                                .size(13)
                                .weight(680)
                                .color(if playing { p.danger } else { Color::WHITE }),
                        )
                        .key("perf-toggle")
                        .ax_id("perf-toggle")
                        .label(if playing {
                            "Pause the canvas"
                        } else {
                            "Play the canvas"
                        })
                        .grow()
                        .h(44)
                        .rounded_full()
                        .bg(if playing {
                            p.danger.alpha(0.14)
                        } else {
                            p.accent
                        })
                        .on_click(|this: &mut Barista, _, cx| this.toggle_play(cx)),
                    )
                    .child(
                        glass_button(
                            col()
                                .w(44)
                                .h(44)
                                .items_center()
                                .justify_center()
                                .child(symbol("sparkles").size(14).color(p.text)),
                        )
                        .key("perf-sprinkle")
                        .ax_id("perf-sprinkle")
                        .label("Add energy to the canvas")
                        .on_click(|this: &mut Barista, _, cx| {
                            this.energy = (this.energy + 0.5).min(4.0);
                            cx.haptic(Haptic::Rigid);
                        }),
                    )
                    .child(
                        glass_button(
                            col()
                                .w(44)
                                .h(44)
                                .items_center()
                                .justify_center()
                                .child(symbol("arrow.counterclockwise").size(14).color(p.text)),
                        )
                        .key("perf-reset")
                        .ax_id("perf-reset")
                        .label("Reset the canvas")
                        .on_click(|this: &mut Barista, _, cx| {
                            this.energy = 1.0;
                            this.frozen = 0.0;
                            this.started = std::time::Instant::now();
                            cx.haptic(Haptic::Soft);
                        }),
                    ),
            )
    }

    /// The playground's floating readout: a real Liquid Glass slab over the running canvas, its lines
    /// drawn above the glass in the window's second Metal layer.
    fn hud(&self, p: &Palette, cx: &mut Cx, t: f32) -> Node {
        let safe = cx.safe_area();
        let frames = cx.frames();
        let scale = cx.scale_factor();
        let kb = cx.keyboard_inset();
        stack()
            .absolute()
            .left(20)
            .right(20)
            .top(16)
            .h(76)
            .child(native::glass(20).key("hud-glass").size_full())
            .child(
                col()
                    .absolute()
                    .inset(0)
                    .above_native()
                    .px(14)
                    .py(10)
                    .gap(3)
                    .justify_center()
                    .child(
                        row()
                            .gap(7)
                            .items_center()
                            .child(col().w(8).h(8).rounded_full().bg(if self.playing {
                                p.good
                            } else {
                                rgb(0xff9f0a)
                            }))
                            .child(
                                text(if self.playing {
                                    "Display link running"
                                } else {
                                    "Idle — no frames at all"
                                })
                                .size(11)
                                .weight(660)
                                .color(p.text),
                            )
                            .child(spacer())
                            .child(
                                text(format!("{frames}"))
                                    .size(11)
                                    .mono()
                                    .color(p.dim)
                                    .key("hud-frames")
                                    .ax_id("hud-frames"),
                            ),
                    )
                    .child(
                        text(format!(
                            "t {t:6.2}s · energy {:.1}× · {} particles",
                            self.energy, PARTS
                        ))
                        .size(10)
                        .mono()
                        .color(p.dim)
                        .key("hud-clock")
                        .ax_id("hud-clock"),
                    )
                    .child(
                        text(format!(
                            "safe {:.0}/{:.0}/{:.0}/{:.0} · {scale:.1}x · keyboard {kb:.0}",
                            safe.top, safe.right, safe.bottom, safe.left
                        ))
                        .size(10)
                        .mono()
                        .color(p.dim),
                    ),
            )
    }
}

/// The playground's whole scene, a pure function of time so a paused canvas needs no state at all.
fn paint_fields(c: &mut Canvas, b: Rect, t: f32, energy: f32, p: &Palette, dark: bool) {
    let (top, low) = if dark {
        (rgb(0x0c0c16), rgb(0x000000))
    } else {
        (rgb(0xeef1fa), rgb(0xf8f8fc))
    };
    c.rect_gradient(b, 0.0, &Gradient::linear(158.0, &[(0.0, top), (1.0, low)]));
    let center = pt(b.x + b.w * 0.5, b.y + b.h * 0.46);
    let unit = b.w.min(b.h);
    FIELD_PATH.with_borrow_mut(|path| {
        for ring in 0..3 {
            let radius = unit * (0.17 + ring as f32 * 0.1);
            let start = -std::f32::consts::FRAC_PI_2 + t * (0.06 + ring as f32 * 0.04);
            path.clear();
            path.move_to(pt(
                center.x + radius * start.cos(),
                center.y + radius * start.sin(),
            ));
            path.arc(
                center,
                radius,
                start,
                std::f32::consts::TAU * (0.7 + ring as f32 * 0.1),
            );
            c.stroke(path, 1.0, p.line.alpha(2.4));
        }
    });
    for i in 0..PARTS {
        let f = i as f32;
        let speed = 0.16 + (f * 0.017).fract() * 0.5;
        let angle = t * speed + f * 0.37;
        let radius = unit * (0.06 + (f * 0.618).fract() * 0.42) * (1.0 + energy * 0.1);
        let squash = 0.5 + 0.5 * (t * 0.4 + f).sin().abs();
        let hue = ((f * 0.031).fract() + t * 0.02).rem_euclid(1.0);
        let ink = hsv(hue, 0.62, 1.0).alpha(0.9);
        let mut trail = [Point { x: 0.0, y: 0.0 }; TRAIL];
        for (k, p) in trail.iter_mut().enumerate() {
            let a = angle - k as f32 * 0.055;
            *p = pt(
                center.x + radius * a.cos(),
                center.y + radius * a.sin() * squash,
            );
        }
        c.round_polyline(&trail, 1.2, ink.alpha(0.22));
        let head = trail[0];
        c.circle(head, (2.0 + (f % 3.0) * 0.7) * (1.0 + energy * 0.18), ink);
    }
    let y0 = b.y + b.h * 0.74;
    let amp = 24.0 + energy * 18.0;
    FIELD_PATH.with_borrow_mut(|wave| {
        wave.clear();
        wave.move_to(pt(b.x, y0));
        for k in 0..4 {
            let x0 = b.x + b.w * k as f32 / 4.0;
            let x1 = b.x + b.w * (k + 1) as f32 / 4.0;
            let phase = t * 1.5 + k as f32 * 1.3;
            wave.cubic_to(
                pt(x0 + b.w * 0.09, y0 + amp * phase.sin()),
                pt(x1 - b.w * 0.09, y0 - amp * (phase + 1.1).cos()),
                pt(x1, y0),
            );
        }
        c.stroke(wave, 2.4, p.accent.alpha(0.85));
    });
    let glow = Gradient::linear(
        0.0,
        &[
            (0.0, p.accent.alpha(0.0)),
            (0.5, p.accent.alpha(0.12)),
            (1.0, p.accent.alpha(0.0)),
        ],
    );
    let x = b.x + (t * 90.0).rem_euclid(b.w.max(1.0));
    c.rect_gradient(
        Rect::new(x - 40.0, b.y + b.h * 0.55, 80.0, b.h * 0.45),
        0.0,
        &glow,
    );
}
