//! Tab 1: two thousand cards in a masonry that pinches between column densities.

use crate::data::{CARD_SAMPLES, CARDS};
use crate::theme::{Palette, art, glass_button};
use crate::Barista;
use coffee::*;
use std::cell::RefCell;

thread_local! {
    /// The gauge arc every card and the hero sheet stroke, kept between frames: a `Path` owns a
    /// vector, so one per card per frame would be an allocation a card a frame.
    pub(crate) static ART_PATH: RefCell<Path> = RefCell::new(Path::new());
}

impl Barista {
    pub fn gallery(&self, cx: &mut Cx, p: &Palette, dark: bool, safe: &Insets, bar_h: f32) -> Node {
        let pal = *p;
        let columns = self.columns(cx.window_size().w);
        col()
            .size_full()
            .key("gallery")
            .ax_id("gallery")
            .label("Gallery")
            .pt(safe.top)
            .child(
                row()
                    .px(16)
                    .pt(6)
                    .pb(10)
                    .gap(10)
                    .items_center()
                    .child(
                        col()
                            .gap(3)
                            .grow()
                            .child(
                                text("Gallery")
                                    .size(30)
                                    .weight(720)
                                    .color(p.text)
                                    .tracking(-0.5),
                            )
                            .child(
                                text(format!(
                                    "{CARDS} frames · pinch to zoom · {columns} columns"
                                ))
                                .size(12)
                                .color(p.dim),
                            ),
                    )
                    .child(
                        glass_button(
                            col()
                                .w(32)
                                .h(32)
                                .items_center()
                                .justify_center()
                                .child(symbol("minus").size(13).color(p.text)),
                        )
                        .key("gallery-zout")
                        .ax_id("gallery-zout")
                        .label("Larger cards")
                        .on_click(|this: &mut Barista, _, cx| {
                            this.column_w = (this.column_w * 1.15).min(300.0);
                            cx.haptic(Haptic::Light);
                        }),
                    )
                    .child(
                        glass_button(
                            col()
                                .w(32)
                                .h(32)
                                .items_center()
                                .justify_center()
                                .child(symbol("plus").size(13).color(p.text)),
                        )
                        .key("gallery-zin")
                        .ax_id("gallery-zin")
                        .label("More cards per row")
                        .on_click(|this: &mut Barista, _, cx| {
                            this.column_w = (this.column_w / 1.15).max(96.0);
                            cx.haptic(Haptic::Light);
                        }),
                    ),
            )
            .child(
                masonry(CARDS)
                    .key("photo-masonry")
                    .ax_id("photo-masonry")
                    .label("Photo wall")
                    .grow()
                    .px(12)
                    .gap(10)
                    .pb(bar_h + 16.0)
                    .column_width(self.column_w)
                    .item_aspect(move |this: &Barista, i| this.cards.get(i).map_or(1.0, |c| c.ratio))
                    .item(move |this: &Barista, i| this.card(&pal, dark, i))
                    .on_pinch(|this: &mut Barista, e, cx| {
                        let next = (this.column_w / (1.0 + e.value)).clamp(96.0, 300.0);
                        if (next - this.column_w).abs() > 0.5 {
                            this.column_w = next;
                            if e.phase == Phase::Ended {
                                cx.haptic(Haptic::Light);
                            }
                        }
                    }),
            )
    }

    /// How many columns `column_w` wide fit across a window `window_width` wide.
    pub fn columns(&self, window_width: f32) -> usize {
        (((window_width - 24.0) / self.column_w).round() as usize).max(1)
    }

    fn card(&self, p: &Palette, dark: bool, i: usize) -> Node {
        let Some(c) = self.cards.get(i) else { return stack().key(format!("card-gone-{i}")) };
        let (hue, spread, icon, spark) = (c.hue, dark, c.icon, c.spark);
        let frac = ((i as f32 * 0.37).sin() * 0.5 + 0.5).clamp(0.08, 0.96);
        stack()
            .key(format!("card-{i}"))
            .ax_id(format!("card-{i}"))
            .label(format!("{} — {}", c.title, c.meta))
            .clip()
            .rounded(16)
            .bg_gradient(art(hue, spread))
            .border(1, p.line)
            .on_click(move |this: &mut Barista, _, cx| this.open_hero(i, cx))
            .child(
                canvas(move |g, b| {
                    let step = b.w / (CARD_SAMPLES - 1) as f32;
                    let mut points = [Point { x: 0.0, y: 0.0 }; CARD_SAMPLES];
                    for (k, p) in points.iter_mut().enumerate() {
                        *p = pt(
                            b.x + k as f32 * step,
                            b.y + b.h * 0.66 - spark[k] * b.h * 0.3,
                        );
                    }
                    g.round_polyline(&points, 1.6, rgba(0xffffffb8));
                    let r = (b.w * 0.2).clamp(13.0, 26.0);
                    let center = pt(b.x + b.w - r - 14.0, b.y + r + 14.0);
                    let start = -std::f32::consts::FRAC_PI_2;
                    ART_PATH.with_borrow_mut(|path| {
                        path.clear();
                        path.move_to(pt(center.x + r * start.cos(), center.y + r * start.sin()));
                        path.arc(center, r, start, std::f32::consts::TAU * frac);
                        g.stroke(path, 2.5, rgba(0xffffffdd));
                    });
                })
                .size_full(),
            )
            .child(
                row()
                    .absolute()
                    .left(11)
                    .top(11)
                    .items_center()
                    .child(symbol(icon).size(11).color(rgba(0xffffffee))),
            )
            .child(
                col()
                    .absolute()
                    .left(12)
                    .right(12)
                    .bottom(12)
                    .gap(2)
                    .child(
                        text(&c.title)
                            .size(12)
                            .weight(660)
                            .color(Color::WHITE)
                            .truncate(),
                    )
                    .child(text(&c.meta).size(10).color(rgba(0xffffffb4)).truncate()),
            )
    }
}
