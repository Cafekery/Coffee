//! The two system sheets the app presents: a story, and a gallery card as a hero.

use crate::Barista;
use crate::data::CARD_SAMPLES;
use crate::gallery::ART_PATH;
use crate::theme::{art, hsv, palette};
use coffee::*;

/// A story, opened as a sheet. It edits the app's own entity, so closing the sheet loses nothing.
pub struct Story {
    pub app: Entity<Barista>,
    pub id: usize,
    pub popover: Option<PopoverId>,
    pub grown: bool,
    pub _timer: Option<Timer>,
}

impl Story {
    fn close(&mut self, cx: &mut Cx) {
        if let Some(id) = self.popover.take() {
            cx.close_popover(id);
        }
    }
}

impl View for Story {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let dark = cx.is_dark();
        let p = palette(dark);
        let (title, deck, meta, icon, hue, saved) = {
            let app = self.app.read(cx);
            match app.rows.get(self.id) {
                Some(r) => (
                    r.title.clone(),
                    r.deck.clone(),
                    r.meta.clone(),
                    r.icon,
                    r.hue,
                    app.saved.get(self.id).copied().unwrap_or(false),
                ),
                None => (
                    "A story".to_string(),
                    String::new(),
                    String::new(),
                    "cup.and.saucer.fill",
                    0.55,
                    false,
                ),
            }
        };
        let grown = self.grown;
        col()
            .self_start()
            .w_full()
            .p(20)
            .gap(14)
            .key("story")
            .ax_id("story")
            .label("Story")
            .on_key("escape", |this: &mut Story, _, cx| this.close(cx))
            .on_key("cmd-[", |this: &mut Story, _, cx| this.close(cx))
            .child(
                stack()
                    .w_full()
                    .h(if grown { 180.0 } else { 52.0 })
                    .rounded(22)
                    .clip()
                    .key("story-hero")
                    .transition(Spring::BOUNCY)
                    .child(stack().size_full().bg_gradient(art(hue, dark)))
                    .child(
                        col()
                            .size_full()
                            .items_center()
                            .justify_center()
                            .child(symbol(icon).size(if grown { 46 } else { 18 }).color(rgba(0xffffffee))),
                    ),
            )
            .child(
                row()
                    .gap(8)
                    .items_center()
                    .child(
                        col()
                            .w(26)
                            .h(26)
                            .rounded_full()
                            .bg_gradient(Gradient::linear(140.0, &[(0.0, hsv(hue, 0.7, 1.0)), (1.0, hsv(hue + 0.2, 0.7, 0.9))]))
                            .items_center()
                            .justify_center()
                            .child(symbol("cup.and.saucer.fill").size(11).color(Color::WHITE)),
                    )
                    .child(text(meta).size(11).weight(620).color(p.dim))
                    .child(spacer())
                    .child(text(if saved { "Saved" } else { "Read" }).size(11).weight(620).color(if saved { p.accent } else { p.dim })),
            )
            .child(text(title).size(24).weight(730).color(p.text).tracking(-0.3))
            .child(text(deck).size(14).color(p.dim).line_height(1.35))
            .child(
                text("Barista keeps a log of every pour, so the graph at the bottom of a recipe is yours, not ours. Swipe down, or tap Close, to go back to the feed.")
                    .size(13)
                    .color(p.text)
                    .line_height(1.4),
            )
            .child(
                row()
                    .gap(10)
                    .items_center()
                    .child(
                        button(text(if saved { "Saved" } else { "Save" }).size(13).weight(680).color(if saved { p.accent } else { Color::WHITE }))
                            .key("story-save")
                            .ax_id("story-save")
                            .label(if saved { "Remove from saved" } else { "Save story" })
                            .px(18)
                            .h(38)
                            .rounded_full()
                            .bg(if saved { p.accent.alpha(0.16) } else { p.accent })
                            .on_click(move |this: &mut Story, _, cx| {
                                let id = this.id;
                                this.app.update(cx, |app, cx| app.toggle_save(id, cx));
                            }),
                    )
                    .child(
                        button(text("Share").size(13).weight(680).color(p.text))
                            .key("story-share")
                            .ax_id("story-share")
                            .label("Share the story")
                            .px(18)
                            .h(38)
                            .rounded_full()
                            .bg(p.fill)
                            .on_click(move |this: &mut Story, _, cx| {
                                let id = this.id;
                                let title = this.app.read(cx).rows.get(id).map(|r| r.title.clone()).unwrap_or_default();
                                cx.share(format!("{title} — a story from Barista"), None);
                                cx.haptic(Haptic::Success);
                            }),
                    )
                    .child(spacer())
                    .child(
                        button(symbol("xmark").size(12).color(p.text))
                            .key("story-close")
                            .ax_id("story-close")
                            .label("Close the story")
                            .w(38)
                            .h(38)
                            .rounded_full()
                            .bg(p.fill)
                            .on_click(|this: &mut Story, _, cx| this.close(cx)),
                    ),
            )
    }
}

/// A gallery card, opened as a hero sheet that springs from a strip into its card.
pub struct Hero {
    pub app: Entity<Barista>,
    pub id: usize,
    pub popover: Option<PopoverId>,
    pub grown: bool,
    pub liked: bool,
    pub _timer: Option<Timer>,
}

impl Hero {
    fn close(&mut self, cx: &mut Cx) {
        if let Some(id) = self.popover.take() {
            cx.close_popover(id);
        }
    }
}

impl View for Hero {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let dark = cx.is_dark();
        let p = palette(dark);
        let (title, meta, icon, hue, spark) = {
            let app = self.app.read(cx);
            match app.cards.get(self.id) {
                Some(c) => (c.title.clone(), c.meta.clone(), c.icon, c.hue, c.spark),
                None => (
                    "A card".to_string(),
                    String::new(),
                    "sparkles",
                    0.5,
                    [0.5; CARD_SAMPLES],
                ),
            }
        };
        let (grown, liked) = (self.grown, self.liked);
        let frac = ((self.id as f32 * 0.37).sin() * 0.5 + 0.5).clamp(0.08, 0.96);
        col()
            .self_start()
            .w_full()
            .p(20)
            .gap(14)
            .key("hero")
            .ax_id("hero")
            .label("Card")
            .on_key("escape", |this: &mut Hero, _, cx| this.close(cx))
            .on_key("cmd-[", |this: &mut Hero, _, cx| this.close(cx))
            .child(
                stack()
                    .w_full()
                    .h(if grown { 300.0 } else { 60.0 })
                    .rounded(24)
                    .clip()
                    .key("hero-card")
                    .transition(Spring::BOUNCY)
                    .bg_gradient(art(hue, dark))
                    .child(
                        canvas(move |g, b| {
                            let step = b.w / (CARD_SAMPLES - 1) as f32;
                            let mut points = [Point { x: 0.0, y: 0.0 }; CARD_SAMPLES];
                            for (k, p) in points.iter_mut().enumerate() {
                                *p = pt(b.x + k as f32 * step, b.y + b.h * 0.7 - spark[k] * b.h * 0.28);
                            }
                            g.round_polyline(&points, 2.4, rgba(0xffffffee));
                            let r = (b.w * 0.16).clamp(18.0, 40.0);
                            let center = pt(b.x + b.w - r - 20.0, b.y + r + 20.0);
                            let start = -std::f32::consts::FRAC_PI_2;
                            ART_PATH.with_borrow_mut(|path| {
                                path.clear();
                                path.move_to(pt(center.x + r * start.cos(), center.y + r * start.sin()));
                                path.arc(center, r, start, std::f32::consts::TAU * frac);
                                g.stroke(path, 3.0, rgba(0xffffffee));
                            });
                        })
                        .size_full(),
                    )
                    .child(row().absolute().left(14).top(14).items_center().child(symbol(icon).size(14).color(rgba(0xffffffee))))
                    .child(
                        col()
                            .absolute()
                            .left(14)
                            .right(14)
                            .bottom(14)
                            .gap(2)
                            .child(text(title.clone()).size(15).weight(700).color(Color::WHITE).truncate())
                            .child(text(meta.clone()).size(11).color(rgba(0xffffffbb)).truncate()),
                    ),
            )
            .child(
                row()
                    .gap(10)
                    .items_center()
                    .child(text(title).size(20).weight(710).color(p.text).grow().truncate())
                    .child(
                        button(symbol(if liked { "heart.fill" } else { "heart" }).size(15).color(if liked { p.danger } else { p.text }))
                            .key("hero-like")
                            .ax_id("hero-like")
                            .label(if liked { "Unlike the card" } else { "Like the card" })
                            .w(38)
                            .h(38)
                            .rounded_full()
                            .bg(p.fill)
                            .on_click(|this: &mut Hero, _, cx| {
                                this.liked = !this.liked;
                                cx.haptic(if this.liked { Haptic::Success } else { Haptic::Light });
                            }),
                    )
                    .child(
                        button(text("Close").size(13).weight(680).color(Color::WHITE))
                            .key("hero-close")
                            .ax_id("hero-close")
                            .label("Close the card")
                            .px(18)
                            .h(38)
                            .rounded_full()
                            .bg(p.accent)
                            .on_click(|this: &mut Hero, _, cx| this.close(cx)),
                    ),
            )
            .child(text(meta).size(12).color(p.dim))
            .child(
                text("Painted entirely by Coffee's canvas: a polyline of the card's own samples and an arc gauge, at whatever the display link asks for.")
                    .size(12)
                    .color(p.dim)
                    .line_height(1.4),
            )
    }
}
