//! Tab 0: ten thousand stories, filtered live, in a virtualized list.

use crate::data::{CATEGORIES, ROW_H};
use crate::theme::{Palette, art, glass_button, hsv};
use crate::Barista;
use coffee::*;

impl Barista {
    pub fn feed(&self, p: &Palette, dark: bool, safe: &Insets, bar_h: f32) -> Node {
        let pal = *p;
        let count = self.visible.len();
        let mut screen = col()
            .size_full()
            .key("feed")
            .ax_id("feed")
            .label("Feed")
            .pt(safe.top)
            .child(self.feed_header(p))
            .child(
                row()
                    .px(16)
                    .pb(10)
                    .gap(8)
                    .items_center()
                    .child(
                        native::search_field(&self.query)
                            .key("feed-search")
                            .ax_id("feed-search")
                            .label("Search stories")
                            .grow()
                            .h(38)
                            .on_change(|this: &mut Barista, e, _| {
                                this.query = e.text.to_string();
                                this.refilter();
                            }),
                    )
                    .child(
                        glass_button(
                            col()
                                .w(30)
                                .h(30)
                                .items_center()
                                .justify_center()
                                .child(symbol("xmark").size(11).color(p.dim)),
                        )
                        .key("feed-clear")
                        .ax_id("feed-clear")
                        .label("Clear the search")
                        .on_click(|this: &mut Barista, _, cx| {
                            this.query.clear();
                            this.refilter();
                            cx.scroll_to("feed-list", pt(0.0, 0.0), false);
                            cx.haptic(Haptic::Light);
                        }),
                    ),
            )
            .child(self.chips(p))
            .child(
                row()
                    .px(16)
                    .pb(6)
                    .items_center()
                    .child(
                        text(format!("{count} stories"))
                            .size(11)
                            .weight(640)
                            .color(p.dim)
                            .tracking(0.4),
                    )
                    .child(spacer())
                    .child(
                        text(if self.query.is_empty() {
                            "Latest"
                        } else {
                            "Best match"
                        })
                        .size(11)
                        .color(p.dim),
                    ),
            );
        screen = if count == 0 {
            screen.child(self.empty_feed(p))
        } else {
            screen.child(
                list(count)
                    .key("feed-list")
                    .ax_id("feed-list")
                    .label(format!("{count} stories"))
                    .grow()
                    .pb(bar_h + 16.0)
                    .item_height(ROW_H)
                    .item(move |this: &Barista, i| this.feed_row(&pal, dark, i)),
            )
        };
        screen
    }

    fn feed_header(&self, p: &Palette) -> Node {
        row()
            .px(16)
            .pt(6)
            .pb(8)
            .gap(12)
            .items_center()
            .child(
                col()
                    .gap(3)
                    .grow()
                    .child(
                        text("Barista")
                            .size(30)
                            .weight(720)
                            .color(p.text)
                            .tracking(-0.5),
                    )
                    .child(
                        text(format!(
                            "{} stories · {} saved",
                            self.visible.len(),
                            self.saved.iter().filter(|s| **s).count()
                        ))
                        .size(12)
                        .color(p.dim),
                    ),
            )
            .child(
                glass_button(
                    row()
                        .gap(6)
                        .px(10)
                        .h(30)
                        .items_center()
                        .child(symbol("flame.fill").size(11).color(hsv(0.07, 0.92, 1.0)))
                        .child(text("12").size(12).weight(660).color(p.text)),
                )
                .key("feed-streak")
                .ax_id("feed-streak")
                .label("A twelve day brew streak")
                .on_click(|_: &mut Barista, _, cx| cx.haptic(Haptic::Success)),
            )
            .child(
                button(
                    stack()
                        .w(34)
                        .h(34)
                        .rounded_full()
                        .bg_gradient(Gradient::linear(
                            140.0,
                            &[(0.0, hsv(0.55, 0.72, 1.0)), (1.0, hsv(0.73, 0.72, 0.94))],
                        ))
                        .child(
                            col()
                                .size_full()
                                .items_center()
                                .justify_center()
                                .child(text("NF").size(11).weight(720).color(Color::WHITE)),
                        ),
                )
                .key("feed-avatar")
                .ax_id("feed-avatar")
                .label("Your account, Nadia Farah")
                .on_click(|_: &mut Barista, _, cx| cx.haptic(Haptic::Medium)),
            )
    }

    fn chips(&self, p: &Palette) -> Node {
        row()
            .key("chips")
            .ax_id("chips")
            .label("Categories")
            .wrap()
            .px(16)
            .gap(8)
            .pb(10)
            .children(CATEGORIES.iter().enumerate().map(|(i, name)| {
                let on = self.category == i;
                button(
                    text(*name)
                        .size(12)
                        .weight(if on { 660 } else { 560 })
                        .color(if on { Color::WHITE } else { p.text }),
                )
                .key(format!("chip-{i}"))
                .ax_id(format!("chip-{i}"))
                .label(format!("{name} category"))
                .px(13)
                .h(30)
                .rounded_full()
                .bg(if on { p.accent } else { p.fill })
                .on_click(move |this: &mut Barista, _, cx| {
                    if this.category != i {
                        this.category = i;
                        this.refilter();
                        cx.scroll_to("feed-list", pt(0.0, 0.0), false);
                        cx.haptic(Haptic::Selection);
                    }
                })
            }))
    }

    fn empty_feed(&self, p: &Palette) -> Node {
        col()
            .grow()
            .items_center()
            .justify_center()
            .gap(10)
            .p(30)
            .child(symbol("cup.and.saucer").size(34).color(p.dim))
            .child(text("Nothing steeping").size(16).weight(660).color(p.text))
            .child(
                text(format!("No story matches {:?}.", self.query))
                    .size(12)
                    .color(p.dim)
                    .text_center(),
            )
    }

    fn feed_row(&self, p: &Palette, dark: bool, pos: usize) -> Node {
        let Some(&id) = self.visible.get(pos) else { return row().h(ROW_H).key(format!("row-gone-{pos}")) };
        let Some(r) = self.rows.get(id) else { return row().h(ROW_H).key(format!("row-gone-{pos}")) };
        let art = art(r.hue, dark);
        let unread = r.unread;
        let saved = self.saved.get(id).copied().unwrap_or(false);
        row()
            .h(ROW_H)
            .px(16)
            .gap(12)
            .items_center()
            .key(format!("row-{id}"))
            .ax_id(format!("row-{id}"))
            .label(format!("{} — {}", r.title, r.deck))
            .on_click(move |this: &mut Barista, _, cx| this.open_story(id, cx))
            .on_right_click(move |this: &mut Barista, _, cx| this.row_menu(id, cx, None))
            .child(
                stack()
                    .w(46)
                    .h(46)
                    .rounded(14)
                    .clip()
                    .child(stack().size_full().bg_gradient(art))
                    .child(
                        col().size_full().items_center().justify_center().child(
                            text(&r.initial)
                                .size(17)
                                .weight(760)
                                .color(rgba(0xffffffee)),
                        ),
                    ),
            )
            .child(
                col()
                    .gap(3)
                    .grow()
                    .child(
                        row()
                            .gap(6)
                            .items_center()
                            .child(text(&r.title).size(15).weight(640).color(p.text).truncate())
                            .child(unread.then(|| col().w(6).h(6).rounded_full().bg(p.accent))),
                    )
                    .child(text(&r.deck).size(12).color(p.dim).truncate())
                    .child(
                        row()
                            .gap(6)
                            .items_center()
                            .child(symbol(r.icon).size(9).color(p.accent))
                            .child(text(&r.meta).size(10).weight(560).color(p.dim))
                            .child(text("·").size(10).color(p.dim))
                            .child(text(&r.amp).size(10).mono().color(p.dim)),
                    ),
            )
            .child(unread.then(|| symbol("circle.fill").size(7).color(p.accent)))
            .child(
                button(symbol("ellipsis").size(14).color(p.dim))
                    .key(format!("row-more-{id}"))
                    .ax_id(format!("row-more-{id}"))
                    .label("Story actions")
                    .w(28)
                    .h(28)
                    .rounded_full()
                    .on_click(move |this: &mut Barista, _, cx| {
                        let anchor = cx
                            .anchor(&format!("row-more-{id}"))
                            .or_else(|| cx.anchor(&format!("row-{id}")));
                        this.row_menu(id, cx, anchor);
                    }),
            )
            .when(saved, |n| n.bg(p.fill))
    }

    /// The row's menu: `at` some rect it hangs from as a native UIMenu does (a touch), or `None` to
    /// pop at the pointer (a long press or a right click, `cx.context_menu`).
    pub fn row_menu(&mut self, id: usize, cx: &mut Cx, at: Option<Rect>) {
        let app = cx.entity::<Barista>();
        let menu = Menu::new("")
            .action("Save for later", move |this: &mut Barista, _, cx| {
                this.toggle_save(id, cx)
            })
            .icon("bookmark")
            .checked(&app, move |this: &Barista| {
                this.saved.get(id).copied().unwrap_or(false)
            })
            .action("Mark as unread", move |this: &mut Barista, _, cx| {
                this.mark_unread(id, cx)
            })
            .icon("envelope.badge")
            .separator()
            .action("Copy the title", move |this: &mut Barista, _, _| {
                this.copy_title(id)
            })
            .icon("doc.on.doc")
            .action("Share…", move |_this: &mut Barista, _, cx| {
                let app = cx.entity::<Barista>();
                cx.alert(
                    Alert::new("Share this story")
                        .message("A real native alert, shown from a menu row.")
                        .button("Copy link")
                        .button("Cancel"),
                    &app,
                    |this: &mut Barista, e, cx| {
                        if e.button == 0 {
                            let row = this.menu_row;
                            this.copy_title(row);
                            cx.haptic(Haptic::Success);
                        }
                    },
                );
            })
            .icon("square.and.arrow.up")
            .separator()
            .action("Hide this story", move |this: &mut Barista, _, cx| {
                this.hide(id, cx)
            })
            .icon("eye.slash");
        self.menu_row = id;
        match at {
            Some(anchor) => cx.pop_up_menu(menu, anchor, None),
            None => cx.context_menu(menu),
        }
        cx.haptic(Haptic::Light);
    }
}
