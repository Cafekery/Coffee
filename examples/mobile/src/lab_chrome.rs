//! Lab page 1: every piece of system chrome an app can put up on a phone — the toolbar, the app's
//! menus and hardware shortcuts, a context menu with every kind of row, a pop-up action sheet, a
//! popover that holds hosted controls, multi-button alerts, both document pickers and the share sheet.

use crate::theme::{Palette, control_row, fixed, palette, section, small_button};
use crate::{Barista, NO_ANSWER};
use coffee::*;

impl Barista {
    pub fn chrome_page(&self, p: &Palette) -> Node {
        col()
            .gap(12)
            .child(section(
                p,
                "SYSTEM TOOLBAR",
                col()
                    .gap(10)
                    .child(control_row(
                        p,
                        "UIKit toolbar",
                        native::switch(self.toolbar_on)
                            .key("chrome-toolbar-toggle")
                            .ax_id("chrome-toolbar-toggle")
                            .label("The system toolbar")
                            .w(46)
                            .h(28)
                            .on_change(|this: &mut Barista, e, cx| {
                                this.set_toolbar(cx, e.value > 0.5)
                            }),
                    ))
                    .child(
                        text(format!(
                            "bookmark={} · `coffee toolbar` lists it",
                            self.bookmarked
                        ))
                        .size(10)
                        .color(p.dim)
                        .key("chrome-toolbar-state")
                        .ax_id("chrome-toolbar-state"),
                    ),
            ))
            .child(section(
                p,
                "APP MENUS & SHORTCUTS",
                col()
                    .gap(8)
                    .child(
                        text("Barista, Edit and Lab are installed: `coffee menubar` lists them.")
                            .size(10)
                            .color(p.dim),
                    )
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(
                                button(text("Press ⌘L").size(12).weight(660).color(p.accent))
                                    .key("chrome-promo-lock")
                                    .ax_id("chrome-promo-lock")
                                    .label("Toggle the ProMotion lock")
                                    .px(12)
                                    .h(34)
                                    .rounded_full()
                                    .bg(p.accent.alpha(0.14))
                                    .on_click(|this: &mut Barista, _, _| {
                                        this.promo_lock = !this.promo_lock
                                    }),
                            )
                            .child(
                                text(format!(
                                    "lock={} · the same row the Lab menu carries",
                                    self.promo_lock
                                ))
                                .size(10)
                                .color(p.dim),
                            ),
                    ),
            ))
            .child(section(
                p,
                "CONTEXT MENU · LONG PRESS",
                col()
                    .gap(10)
                    .child(
                        col()
                            .size_full()
                            .h(96)
                            .rounded(14)
                            .bg(p.fill)
                            .border(1, p.line)
                            .items_center()
                            .justify_center()
                            .gap(4)
                            .key("chrome-context-target")
                            .ax_id("chrome-context-target")
                            .label("Long press for a context menu")
                            .on_click(|_: &mut Barista, _, cx| cx.haptic(Haptic::Light))
                            .on_right_click(|this: &mut Barista, _, cx| this.open_context_menu(cx))
                            .child(symbol("hand.tap").size(18).color(p.accent))
                            .child(text("Long press here").size(12).weight(620).color(p.text))
                            .child(
                                text("checked, mixed, disabled, a symbol and a submenu")
                                    .size(10)
                                    .color(p.dim),
                            ),
                    )
                    .child(
                        text(format!("last pick {}", self.ctx_pick))
                            .size(10)
                            .color(p.dim),
                    ),
            ))
            .child(section(
                p,
                "ACTION SHEET · POP-UP MENU",
                row()
                    .gap(10)
                    .items_center()
                    .child(
                        small_button(p, "Sort the wall", "chrome-popup-menu").on_click(
                            |this: &mut Barista, _, cx| {
                                let at = cx.anchor("chrome-popup-menu");
                                this.open_sort_menu(cx, at);
                            },
                        ),
                    )
                    .child(
                        text(format!("sort={}", self.sort))
                            .size(10)
                            .mono()
                            .color(p.dim),
                    ),
            ))
            .child(section(
                p,
                "POPOVER · SHEET",
                col()
                    .gap(10)
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(
                                small_button(p, "Open popover", "chrome-open-popover").on_click(
                                    |this: &mut Barista, _, cx| {
                                        let anchor = cx.anchor("chrome-open-popover");
                                        this.open_chrome_popover(cx, anchor);
                                    },
                                ),
                            )
                            .child(
                                small_button(p, "Open from toolbar", "chrome-open-anchor")
                                    .on_click(|this: &mut Barista, _, cx| {
                                        let at = cx.toolbar_item_frame(cx.this_window(), "anchor");
                                        this.open_chrome_popover(cx, at);
                                    }),
                            )
                            .child(spacer())
                            .child(
                                text(format!(
                                    "closed={} · coffee={}",
                                    self.pop_closed, self.pop_coffee
                                ))
                                .size(10)
                                .mono()
                                .color(p.dim),
                            ),
                    )
                    .child(
                        text(
                            "The popover holds a Coffee button and two hosted controls of its own.",
                        )
                        .size(10)
                        .color(p.dim),
                    ),
            ))
            .child(section(
                p,
                "NATIVE ALERTS",
                col()
                    .gap(10)
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(
                                small_button(p, "Two buttons", "open-alert").on_click(
                                    |this: &mut Barista, _, cx| this.open_simple_alert(cx),
                                ),
                            )
                            .child(
                                small_button(p, "Three buttons", "chrome-alert-full")
                                    .on_click(|this: &mut Barista, _, cx| this.open_full_alert(cx)),
                            ),
                    )
                    .child(
                        text(format!(
                            "answer {} · button {} · suppressed {}",
                            self.alert_answer, self.alert_btn, self.alert_suppressed
                        ))
                        .size(10)
                        .color(p.dim)
                        .key("alert-answer")
                        .ax_id("alert-answer"),
                    ),
            ))
            .child(section(
                p,
                "DOCUMENT PICKERS",
                col()
                    .gap(10)
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(
                                small_button(p, "Import roast", "chrome-open-panel")
                                    .on_click(|this: &mut Barista, _, cx| this.open_doc_panel(cx)),
                            )
                            .child(
                                small_button(p, "Export roast", "chrome-save-panel")
                                    .on_click(|this: &mut Barista, _, cx| this.save_doc_panel(cx)),
                            ),
                    )
                    .child(
                        text(format!(
                            "import={} · export={}",
                            self.open_panel, self.save_panel
                        ))
                        .size(10)
                        .color(p.dim),
                    ),
            ))
            .child(section(
                p,
                "SHARE SHEET",
                row()
                    .gap(10)
                    .items_center()
                    .child(
                        small_button(p, "Share the URL", "chrome-share-url").on_click(
                            |this: &mut Barista, _, cx| {
                                this.share_state = 1;
                                cx.share("https://example.com/barista", None);
                                cx.haptic(Haptic::Success);
                            },
                        ),
                    )
                    .child(
                        text(format!("share={}", self.share_state))
                            .size(10)
                            .mono()
                            .color(p.dim),
                    ),
            ))
    }

    /// Gives the window a real toolbar, or takes it away: the items' looks are read from app state
    /// after every turn, so the bookmark row fills in without the bar being rebuilt.
    pub fn set_toolbar(&mut self, cx: &mut Cx, on: bool) {
        let window = cx.this_window();
        self.toolbar_on = on;
        if !on {
            cx.toolbar(window, Toolbar::new());
            return;
        }
        let app = cx.entity::<Barista>();
        let bar = Toolbar::new()
            .item(
                "bookmark",
                "bookmark",
                "Bookmark",
                &app,
                |this: &mut Barista, _, cx| {
                    this.bookmarked = !this.bookmarked;
                    cx.haptic(Haptic::Light);
                },
            )
            .symbol_when(&app, |this: &Barista| this.bookmarked, "bookmark.fill")
            .selected(&app, |this: &Barista| this.bookmarked)
            .flexible_space()
            .item(
                "filter",
                "line.3.horizontal.decrease.circle",
                "Filter",
                &app,
                |this: &mut Barista, _, cx| {
                    let at = cx.toolbar_item_frame(cx.this_window(), "filter");
                    this.open_sort_menu(cx, at);
                },
            )
            .space()
            .item(
                "anchor",
                "rectangle.stack",
                "Popover",
                &app,
                |this: &mut Barista, _, cx| {
                    let anchor = cx.toolbar_item_frame(cx.this_window(), "anchor");
                    this.open_chrome_popover(cx, anchor);
                },
            );
        cx.toolbar(window, bar);
        cx.haptic(Haptic::Medium);
    }

    /// The rich context menu a long press (or a right click) pops: a checked row, a mixed one, an
    /// unchecked one, an SF Symbol, a disabled row, a destructive-looking one and a submenu.
    pub fn open_context_menu(&mut self, cx: &mut Cx) {
        let app = cx.entity::<Barista>();
        let menu = Menu::new("")
            .action("Pin to Top", |this: &mut Barista, _, cx| {
                this.ctx_pinned = !this.ctx_pinned;
                this.ctx_pick = 1;
                cx.haptic(Haptic::Light);
            })
            .checked(&app, |this: &Barista| this.ctx_pinned)
            .icon("pin")
            .action("Sync Partial", |this: &mut Barista, _, _| this.ctx_pick = 4)
            .mark(&app, |_| Mark::Mixed)
            .icon("arrow.triangle.2.circlepath")
            .action("Archive", |this: &mut Barista, _, _| this.ctx_pick = 5)
            .checked(&app, |_| false)
            .icon("archivebox")
            .action("Sparkle it", |this: &mut Barista, _, _| this.ctx_pick = 6)
            .icon("sparkles")
            .separator()
            .action("Unavailable", |_: &mut Barista, _, _| {})
            .enabled(&app, |_| false)
            .action("Delete forever", |this: &mut Barista, _, cx| {
                this.ctx_pick = 7;
                cx.haptic(Haptic::Warning);
            })
            .icon("trash")
            .separator()
            .submenu(
                Menu::new("Export As")
                    .action("JSON", |this: &mut Barista, _, _| this.ctx_pick = 2)
                    .icon("curlybraces")
                    .action("Markdown", |this: &mut Barista, _, _| this.ctx_pick = 3)
                    .icon("text.alignleft"),
            )
            .icon("square.and.arrow.up");
        cx.context_menu(menu);
        cx.haptic(Haptic::Medium);
    }

    /// The action sheet a pop-up menu is on iOS: the rows hang over the control that asked.
    pub fn open_sort_menu(&mut self, cx: &mut Cx, at: Option<Rect>) {
        let anchor = at.unwrap_or_else(|| Rect::new(16.0, 240.0, 160.0, 34.0));
        let menu = Menu::new("Sort the wall")
            .action("Sort by Recent", |this: &mut Barista, _, cx| {
                this.sort = 1;
                cx.haptic(Haptic::Selection);
            })
            .action("Sort by Rating", |this: &mut Barista, _, cx| {
                this.sort = 2;
                cx.haptic(Haptic::Selection);
            })
            .action("Sort by Roast", |this: &mut Barista, _, cx| {
                this.sort = 3;
                cx.haptic(Haptic::Selection);
            });
        cx.pop_up_menu(menu, anchor, None);
    }

    /// A sheet of Coffee's own with hosted controls inside it.
    pub fn open_chrome_popover(&mut self, cx: &mut Cx, anchor: Option<Rect>) {
        let anchor = anchor.unwrap_or_else(|| Rect::new(24.0, 260.0, 180.0, 34.0));
        let app = cx.entity::<Barista>();
        let sheet = cx.new(ChromeSheet {
            app,
            popover: None,
            coffee: 0,
            switch_on: self.pop_switch,
            slider: self.pop_slider,
        });
        let popover = cx.popover(
            Popover::new(anchor, Edge::Bottom)
                .behavior(PopoverBehavior::Transient)
                .size(320, 380),
            sheet,
        );
        sheet.update(cx, |s, _| s.popover = Some(popover));
        cx.on_popover_closed(popover, &app, |this: &mut Barista, _| {
            this.pop_closed += 1;
        });
        cx.haptic(Haptic::Light);
    }

    fn open_simple_alert(&mut self, cx: &mut Cx) {
        let app = cx.entity::<Barista>();
        self.alert_answer = "asked".to_string();
        self.alert_btn = NO_ANSWER;
        cx.alert(
            Alert::new("Delete this draft?")
                .message("This can't be undone. The brew stays in your history.")
                .destructive_button("Delete")
                .button("Keep"),
            &app,
            |this: &mut Barista, e, cx| {
                this.alert_btn = e.button;
                this.alert_answer = if e.button == 0 {
                    "deleted".to_string()
                } else {
                    "kept".to_string()
                };
                cx.haptic(if e.button == 0 {
                    Haptic::Warning
                } else {
                    Haptic::Light
                });
            },
        );
    }

    fn open_full_alert(&mut self, cx: &mut Cx) {
        let app = cx.entity::<Barista>();
        self.alert_answer = "asked".to_string();
        self.alert_btn = NO_ANSWER;
        self.alert_suppressed = false;
        cx.alert(
            Alert::new("Save this roast?")
                .message("Save the profile, discard the changes, or keep editing.")
                .button("Save")
                .destructive_button("Discard")
                .button("Cancel")
                .suppression("Remember choice"),
            &app,
            |this: &mut Barista, e, cx| {
                this.alert_btn = e.button;
                this.alert_suppressed = e.suppressed;
                this.alert_answer = ["saved", "discarded", "cancelled"]
                    .get(e.button)
                    .copied()
                    .unwrap_or("asked")
                    .to_string();
                cx.haptic(if e.button == 1 {
                    Haptic::Warning
                } else {
                    Haptic::Success
                });
            },
        );
    }

    fn open_doc_panel(&mut self, cx: &mut Cx) {
        let app = cx.entity::<Barista>();
        self.open_panel = 1;
        cx.open_panel(
            OpenPanel::files()
                .prompt("Import Roast")
                .multiple()
                .types(&["json", "txt"]),
            &app,
            |this: &mut Barista, e, cx| {
                this.open_panel = 2;
                this.dropped_text = e
                    .paths
                    .first()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                cx.haptic(Haptic::Success);
            },
        );
    }

    fn save_doc_panel(&mut self, cx: &mut Cx) {
        let app = cx.entity::<Barista>();
        self.save_panel = 1;
        cx.save_panel(
            SavePanel::new()
                .name("roast-profile.json")
                .types(&["json"])
                .directory("/tmp"),
            &app,
            |this: &mut Barista, e, cx| {
                this.save_panel = 2;
                this.dropped_text = e
                    .paths
                    .first()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                cx.haptic(Haptic::Success);
            },
        );
    }
}

/// The sheet a popover carries: Coffee's own button beside two hosted controls.
pub struct ChromeSheet {
    pub app: Entity<Barista>,
    pub popover: Option<PopoverId>,
    pub coffee: u32,
    pub switch_on: bool,
    pub slider: f32,
}

impl ChromeSheet {
    fn close(&mut self, cx: &mut Cx) {
        if let Some(id) = self.popover.take() {
            cx.close_popover(id);
        }
    }
}

impl View for ChromeSheet {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let p = palette(cx.is_dark());
        let coffee = self.coffee;
        let (switch_on, slider) = (self.switch_on, self.slider);
        col()
            .self_start()
            .w_full()
            .p(20)
            .gap(14)
            .key("popover")
            .ax_id("popover")
            .label("A presented popover")
            .on_key("escape", |this: &mut ChromeSheet, _, cx| this.close(cx))
            .child(text("A presented popover").size(22).weight(720).color(p.text))
            .child(
                text("Coffee's own button beside two hosted UIKit controls, inside the presented window.")
                    .size(12)
                    .color(p.dim)
                    .line_height(1.35),
            )
            .child(
                button(text(format!("Coffee button · {coffee}")).size(13).weight(680).color(Color::WHITE))
                    .key("pop-coffee-btn")
                    .ax_id("pop-coffee-btn")
                    .label("The popover's Coffee button")
                    .w_full()
                    .h(40)
                    .rounded_full()
                    .bg(p.accent)
                    .on_click(move |this: &mut ChromeSheet, _, cx| {
                        this.coffee += 1;
                        let n = this.coffee;
                        this.app.update(cx, |app, _| app.pop_coffee = n);
                        cx.haptic(Haptic::Light);
                    }),
            )
            .child(control_row(
                &p,
                "Hosted switch",
                native::switch(switch_on)
                    .key("pop-native-switch")
                    .ax_id("pop-native-switch")
                    .label("The popover's hosted switch")
                    .w(46)
                    .h(28)
                    .on_change(move |this: &mut ChromeSheet, e, cx| {
                        this.switch_on = e.value > 0.5;
                        let on = this.switch_on;
                        this.app.update(cx, |app, _| app.pop_switch = on);
                    }),
            ))
            .child(
                row()
                    .gap(10)
                    .items_center()
                    .child(
                        native::slider(slider, 0.0..=1.0)
                            .key("pop-native-slider")
                            .ax_id("pop-native-slider")
                            .label("The popover's hosted slider")
                            .grow()
                            .h(28)
                            .on_change(move |this: &mut ChromeSheet, e, cx| {
                                this.slider = e.value;
                                let value = this.slider;
                                this.app.update(cx, |app, _| app.pop_slider = value);
                            }),
                    )
                    .child(text(fixed(slider, 2)).size(10).mono().color(p.dim)),
            )
            .child(
                row()
                    .gap(10)
                    .items_center()
                    .child(spacer())
                    .child(
                        button(text("Close").size(13).weight(680).color(p.accent))
                            .key("pop-close")
                            .ax_id("pop-close")
                            .label("Close the popover")
                            .px(18)
                            .h(38)
                            .rounded_full()
                            .bg(p.accent.alpha(0.14))
                            .on_click(move |this: &mut ChromeSheet, _, cx| this.close(cx)),
                    ),
            )
    }
}
