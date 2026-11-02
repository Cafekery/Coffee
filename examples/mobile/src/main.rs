//! Barista: an iOS app built with Coffee, and a gallery of its native components.
//!
//! Four screens behind the system's own Liquid Glass tab bar: a 10,000-row feed with live native search, a
//! 2,000-card photo wall that pinches between column densities, a lab of real UIKit beside Coffee's
//! own, and a 120 Hz canvas playground that stops asking for frames when it's paused. The lab is four
//! sub-pages behind a `#lab-page` segmented bar: every built-in `native::*` control, every piece of
//! system chrome (toolbar, menus, context menu, popover, alerts, document pickers, the share sheet),
//! raw `UIView`s of the app's own with a thousand recycling rows, and touch, keyboard, haptics,
//! pasteboard, spring and VoiceOver.
//!
//! Every control carries a `.key(..)`, an `.ax_id(..)` and a `.label(..)`, so `coffee tree`, `tap`,
//! `scroll`, `type`, `a11y`, `perf` and `shot` drive every screen. `#status` and `#lab-status` are two
//! lines of app state that `coffee tree` prints.

mod canvas_art;
mod data;
mod feed;
mod fps;
mod gallery;
mod lab;
mod lab_chrome;
mod lab_controls;
mod lab_hosting;
mod lab_touch;
mod sheets;
mod theme;

use coffee::pasteboard::{self, Item};
use coffee::*;
use data::{Card, StoryRow, seed_cards, seed_rows};
use std::time::{Duration, Instant};
use theme::{Palette, palette, token};

/// The height the system's tab bar takes at the bottom of a screen: 49 points plus the home
/// indicator's inset on a phone, and a flat 64 on a tablet, which is what `UITabBar` measures itself.
pub fn tab_h(width: f32, safe_bottom: f32) -> f32 {
    if cfg!(target_os = "ios") {
        if width >= 700.0 { 64.0 } else { 49.0 + safe_bottom.max(34.0) }
    } else {
        let _ = (width, safe_bottom);
        36.0
    }
}
/// The bar a `UINavigationBar`-style toolbar takes under the top safe area on a phone.
#[cfg(target_os = "ios")]
pub const TOOLBAR_H: f32 = 44.0;
/// Nothing overlays a window's top on a Mac: the toolbar is in the titlebar there.
#[cfg(not(target_os = "ios"))]
pub const TOOLBAR_H: f32 = 0.0;

const TABS: [(&str, &str); 4] = [
    ("house.fill", "Feed"),
    ("square.grid.2x2.fill", "Gallery"),
    ("slider.horizontal.3", "Controls"),
    ("waveform.path.ecg", "Canvas"),
];

/// The system tab bar's own tabs, `(title, SF Symbol)`: what `native::tab_bar` shows, and what a
/// press on `#tab-N` switches to.
const TAB_ITEMS: [(&str, &str); 4] = [
    ("Feed", "house.fill"),
    ("Gallery", "square.grid.2x2.fill"),
    ("Controls", "slider.horizontal.3"),
    ("Canvas", "waveform.path.ecg"),
];

/// The lab's four sub-pages, in the order `#lab-page` shows them.
pub const LAB_PAGES: [&str; 4] = ["Controls", "Chrome", "Hosting", "Touch & A11y"];

/// What `#lab-status` says when an alert or a panel hasn't been answered: not a button index.
pub const NO_ANSWER: usize = 99;

/// One step of a stepper: `value` moved by `delta`, kept inside `range` and on a `step` grid from the
/// range's start.
pub fn stepped(value: f32, delta: f32, range: std::ops::RangeInclusive<f32>, step: f32) -> f32 {
    let (low, high) = (*range.start(), *range.end());
    let moved = (value + delta).clamp(low, high);
    if step > 0.0 {
        let grid = (moved - low) / step;
        (low + (grid - 0.5).ceil() * step).clamp(low, high)
    } else {
        moved
    }
}

/// The next determinate progress value: `0.0` → `0.5` → `1.0` → `0.0`, so one button steps through the
/// whole range and comes back for the next press.
pub fn next_progress(value: f32) -> f32 {
    if value < 0.25 {
        0.5
    } else if value < 0.75 {
        1.0
    } else {
        0.0
    }
}

/// Whether `text` is a `YYYY-MM-DD` date, which is what a date picker reports and `coffee set` sends.
pub fn is_iso_date(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..].iter().all(u8::is_ascii_digit)
}

/// Barista's whole state: what every screen shows.
pub struct Barista {
    pub tab: usize,
    pub started: Instant,
    pub playing: bool,
    pub frozen: f32,
    pub energy: f32,
    pub menus_installed: bool,
    pub rows: Vec<StoryRow>,
    pub visible: Vec<usize>,
    pub query: String,
    pub category: usize,
    pub saved: Vec<bool>,
    pub story_open: bool,
    pub story_popover: Option<PopoverId>,
    pub menu_row: usize,
    pub cards: Vec<Card>,
    pub column_w: f32,
    pub hero_open: bool,
    pub hero_popover: Option<PopoverId>,
    pub lab_page: usize,
    pub btn_hits: u32,
    pub disabled_hits: u32,
    pub def_hits: u32,
    pub checked: bool,
    pub radio: usize,
    pub promotion: bool,
    pub haptics_on: bool,
    pub soft_ui: bool,
    pub switch_disabled_on: bool,
    pub level: f32,
    pub slider_changes: u32,
    pub slider_changed: u32,
    pub slider_ended: u32,
    pub slider_phase: Phase,
    pub detent: i32,
    pub stepper: f32,
    pub period: usize,
    pub theme: usize,
    pub brew: usize,
    pub name: String,
    pub renaming: bool,
    pub rename_draft: String,
    pub dropped_text: String,
    pub secret: String,
    pub secure_len: usize,
    pub secure_ok: bool,
    pub step_field: i32,
    pub lab_query: String,
    pub progress: f32,
    pub spinner_on: bool,
    pub date: String,
    pub color: Color,
    pub bookmarked: bool,
    pub toolbar_on: bool,
    pub promo_lock: bool,
    pub sort: usize,
    pub ctx_pinned: bool,
    pub ctx_pick: usize,
    pub pop_closed: u32,
    pub pop_coffee: u32,
    pub pop_switch: bool,
    pub pop_slider: f32,
    pub alert_btn: usize,
    pub alert_answer: String,
    pub alert_suppressed: bool,
    pub open_panel: usize,
    pub save_panel: usize,
    pub share_state: usize,
    pub uikit_page: usize,
    pub uikit_tv_len: usize,
    pub over_hits: u32,
    pub under_switch: bool,
    pub row_switch: bool,
    pub row_btn_hits: u32,
    pub row_clicks: u32,
    pub note: String,
    pub memo: String,
    pub kb_field: String,
    pub tap_clicks: u32,
    pub drag_began: u32,
    pub drag_moves: u32,
    pub drag_ended: u32,
    pub drag_origin: Point,
    pub drag_dx: f32,
    pub drag_dy: f32,
    pub pad_zoom: f32,
    pub right_clicks: u32,
    pub haptics_fired: u32,
    pub pb_text: String,
    pub spring_ticks: u32,
    pub spring_on: bool,
    pub ax_hits: u32,
}

impl Barista {
    fn new() -> Barista {
        let mut app = Barista {
            tab: 0,
            started: Instant::now(),
            playing: true,
            frozen: 0.0,
            energy: 1.0,
            menus_installed: false,
            rows: seed_rows(),
            visible: Vec::with_capacity(data::FEED_ROWS),
            query: String::new(),
            category: 0,
            saved: vec![false; data::FEED_ROWS],
            story_open: false,
            story_popover: None,
            menu_row: 0,
            cards: seed_cards(),
            column_w: 168.0,
            hero_open: false,
            hero_popover: None,
            lab_page: 0,
            btn_hits: 0,
            disabled_hits: 0,
            def_hits: 0,
            checked: false,
            radio: 0,
            promotion: true,
            haptics_on: true,
            soft_ui: false,
            switch_disabled_on: false,
            level: 0.62,
            slider_changes: 0,
            slider_changed: 0,
            slider_ended: 0,
            slider_phase: Phase::None,
            detent: 6,
            stepper: 4.0,
            period: 1,
            theme: 0,
            brew: 0,
            name: "Nadia Farah".to_string(),
            renaming: false,
            rename_draft: String::new(),
            dropped_text: String::new(),
            secret: String::new(),
            secure_len: 0,
            secure_ok: false,
            step_field: 10,
            lab_query: String::new(),
            progress: 0.0,
            spinner_on: true,
            date: "2026-11-27".to_string(),
            color: rgb(0xd97706),
            bookmarked: false,
            toolbar_on: false,
            promo_lock: false,
            sort: 0,
            ctx_pinned: true,
            ctx_pick: 0,
            pop_closed: 0,
            pop_coffee: 0,
            pop_switch: false,
            pop_slider: 0.4,
            alert_btn: NO_ANSWER,
            alert_answer: "none".to_string(),
            alert_suppressed: false,
            open_panel: 0,
            save_panel: 0,
            share_state: 0,
            uikit_page: 0,
            uikit_tv_len: 0,
            over_hits: 0,
            under_switch: false,
            row_switch: false,
            row_btn_hits: 0,
            row_clicks: 0,
            note: String::new(),
            memo: "Brew log: 18 g in, 36 g out, 27 s.".to_string(),
            kb_field: String::new(),
            tap_clicks: 0,
            drag_began: 0,
            drag_moves: 0,
            drag_ended: 0,
            drag_origin: pt(0.0, 0.0),
            drag_dx: 0.0,
            drag_dy: 0.0,
            pad_zoom: 1.0,
            right_clicks: 0,
            haptics_fired: 0,
            pb_text: String::new(),
            spring_ticks: 0,
            spring_on: false,
            ax_hits: 0,
        };
        app.refilter();
        app
    }

    /// The rows matching the query and the chosen chip, in feed order.
    fn refilter(&mut self) {
        let q = self.query.trim().to_lowercase();
        self.visible.clear();
        for (i, r) in self.rows.iter().enumerate() {
            if r.hidden {
                continue;
            }
            if self.category != 0 && r.tag as usize != self.category {
                continue;
            }
            if !q.is_empty() && !r.lower.contains(&q) {
                continue;
            }
            self.visible.push(i);
        }
    }

    fn toggle_save(&mut self, id: usize, cx: &mut Cx) {
        if let Some(on) = self.saved.get_mut(id) {
            *on = !*on;
            let on = *on;
            cx.haptic(if on { Haptic::Success } else { Haptic::Light });
        }
    }

    fn mark_unread(&mut self, id: usize, cx: &mut Cx) {
        if let Some(r) = self.rows.get_mut(id) {
            r.unread = true;
            cx.haptic(Haptic::Medium);
        }
    }

    fn copy_title(&mut self, id: usize) {
        if let Some(r) = self.rows.get(id) {
            pasteboard::general().set(&[Item::Text(&r.title)]);
        }
    }

    fn hide(&mut self, id: usize, cx: &mut Cx) {
        if let Some(r) = self.rows.get_mut(id) {
            r.hidden = true;
        }
        self.refilter();
        cx.haptic(Haptic::Warning);
    }

    /// Opens a story as a sheet: a `cx.popover` on iPhone is UIKit's own sheet presentation.
    fn open_story(&mut self, id: usize, cx: &mut Cx) {
        if self.story_open {
            return;
        }
        let anchor =
            cx.anchor("feed-list")
                .unwrap_or(Rect::new(0.0, 0.0, cx.window_size().w, data::ROW_H));
        let app = cx.entity::<Barista>();
        let story = cx.new(sheets::Story {
            app,
            id,
            popover: None,
            grown: false,
            _timer: None,
        });
        let popover = cx.popover(
            Popover::new(anchor, Edge::Bottom)
                .behavior(PopoverBehavior::Transient)
                .size(340, 480),
            story,
        );
        let timer = cx.after(
            Duration::from_millis(20),
            &story,
            |s: &mut sheets::Story, _| s.grown = true,
        );
        story.update(cx, |s, _| {
            s.popover = Some(popover);
            s._timer = Some(timer);
        });
        cx.on_popover_closed(popover, &app, |this: &mut Barista, _| {
            this.story_open = false;
            this.story_popover = None;
        });
        self.story_open = true;
        self.story_popover = Some(popover);
        cx.haptic(Haptic::Light);
    }

    /// Opens a gallery card as a hero sheet.
    fn open_hero(&mut self, id: usize, cx: &mut Cx) {
        if self.hero_open {
            return;
        }
        let anchor =
            cx.anchor("photo-masonry")
                .unwrap_or(Rect::new(0.0, 0.0, cx.window_size().w, 240.0));
        let app = cx.entity::<Barista>();
        let hero = cx.new(sheets::Hero {
            app,
            id,
            popover: None,
            grown: false,
            liked: false,
            _timer: None,
        });
        let popover = cx.popover(
            Popover::new(anchor, Edge::Bottom)
                .behavior(PopoverBehavior::Transient)
                .size(340, 520),
            hero,
        );
        let timer = cx.after(
            Duration::from_millis(20),
            &hero,
            |h: &mut sheets::Hero, _| h.grown = true,
        );
        hero.update(cx, |h, _| {
            h.popover = Some(popover);
            h._timer = Some(timer);
        });
        cx.on_popover_closed(popover, &app, |this: &mut Barista, _| {
            this.hero_open = false;
            this.hero_popover = None;
        });
        self.hero_open = true;
        self.hero_popover = Some(popover);
        cx.haptic(Haptic::Medium);
    }

    fn toggle_play(&mut self, cx: &mut Cx) {
        if self.playing {
            self.frozen = self.started.elapsed().as_secs_f32();
            self.playing = false;
        } else {
            self.started = Instant::now() - Duration::from_secs_f32(self.frozen);
            self.playing = true;
            cx.haptic(Haptic::Light);
        }
    }

    /// The safe area, plus the bar a toolbar takes at the top of a phone, so nothing hides under it.
    fn safe(&self, cx: &mut Cx) -> Insets {
        let safe = cx.safe_area();
        Insets {
            top: safe.top + if self.toolbar_on { TOOLBAR_H } else { 0.0 },
            ..safe
        }
    }

    /// The menus: the app menu, Edit (so ⌘Z and friends reach a field), and the lab's own, with a
    /// checkable row (⌘L), a reset (⌘K), a disabled row and a submenu. Installed once, on the first
    /// render: the rows read app state every time they open.
    fn install_menus(&mut self, cx: &mut Cx) {
        if self.menus_installed {
            return;
        }
        self.menus_installed = true;
        let app = cx.entity::<Barista>();
        let lab = Menu::new("Lab")
            .item(
                "ProMotion Lock",
                "cmd-l",
                &app,
                |this: &mut Barista, _, cx| {
                    this.promo_lock = !this.promo_lock;
                    cx.haptic(Haptic::Selection);
                },
            )
            .checked(&app, |this: &Barista| this.promo_lock)
            .item("Reset Lab", "cmd-k", &app, |this: &mut Barista, _, cx| {
                this.reset_lab();
                cx.haptic(Haptic::Warning);
            })
            .separator()
            .item("Unavailable Row", "", &app, |_: &mut Barista, _, _| {})
            .enabled(&app, |_| false)
            .item("Chrome", "", &app, |this: &mut Barista, _, _| {
                this.open_lab_page(1)
            })
            .submenu(
                Menu::new("Deeper").item("Hosting", "", &app, |this: &mut Barista, _, _| {
                    this.open_lab_page(2)
                }),
            )
            .icon("square.stack.3d.up");
        cx.menus(vec![Menu::app(), Menu::edit(), lab]);
    }

    /// Shows `page` of the lab, from the top of its scroll.
    pub fn open_lab_page(&mut self, page: usize) {
        self.lab_page = page.min(LAB_PAGES.len() - 1);
    }

    /// Puts the lab's own counters back, as ⌘K does.
    fn reset_lab(&mut self) {
        self.btn_hits = 0;
        self.def_hits = 0;
        self.checked = false;
        self.radio = 0;
        self.level = 0.62;
        self.slider_changes = 0;
        self.slider_changed = 0;
        self.slider_ended = 0;
        self.stepper = 4.0;
        self.period = 1;
        self.progress = 0.0;
        self.ax_hits = 0;
        self.haptics_fired = 0;
    }

    /// One line of the app's state, which `coffee tree` prints.
    pub fn status(&self, frames: u64, text_scale: f32) -> String {
        format!(
            "barista tab={} rows={} query=[{}] saved={} alert={} story={} hero={} frames={} text={:.2}",
            TABS[self.tab].1.to_lowercase(),
            self.visible.len(),
            self.query,
            self.saved.iter().filter(|s| **s).count(),
            self.alert_answer,
            self.story_open,
            self.hero_open,
            frames,
            text_scale
        )
    }

    /// The lab's state on one line, which `coffee tree` prints. Values carry no spaces (see `token`).
    pub fn lab_status(&self, kb_inset: f32, focused: bool) -> String {
        format!(
            "lab lab_page={} btn_hits={} disabled_hits={} def_hits={} checked={} radio={} promotion={} haptics_on={} soft={} switch_disabled={} slider_val={} slider_changes={} slider_changed={} slider_ended={} slider_phase={:?} stepper={} period={} theme={} brew={} field_text={} rename_open={} dropped_text={} secure_len={} secure_ok={} step_field={} lab_query={} progress={} spinner_on={} date={} color={} bookmarked={} toolbar_on={} promo_lock={} sort={} ctx_pinned={} ctx_pick={} pop_closed={} pop_coffee={} pop_switch={} pop_slider={} alert_btn={} alert_suppressed={} open_panel={} save_panel={} share={} uikit_page={} uikit_tv_len={} made={} freed={} alive={} placed={} removed={} over_hits={} under_switch={} row_btn_hits={} row_clicks={} kb_inset={:.0} coffee_focused={} note={} memo_len={} memo_lines={} kb_field={} tap_clicks={} drag_began={} drag_moves={} drag_ended={} drag_dx={:.0} drag_dy={:.0} pad_zoom={:.2} right_clicks={} haptics_fired={} pb_text={} spring_ticks={} spring_on={} ax_hits={}",
            self.lab_page,
            self.btn_hits,
            self.disabled_hits,
            self.def_hits,
            self.checked,
            self.radio,
            self.promotion,
            self.haptics_on,
            self.soft_ui,
            self.switch_disabled_on,
            theme::fixed(self.level, 2),
            self.slider_changes,
            self.slider_changed,
            self.slider_ended,
            self.slider_phase,
            theme::fixed(self.stepper, 1),
            self.period,
            self.theme,
            self.brew,
            token(&self.name),
            self.renaming,
            token(&self.dropped_text),
            self.secure_len,
            self.secure_ok,
            self.step_field,
            token(&self.lab_query),
            theme::fixed(self.progress, 2),
            self.spinner_on,
            token(&self.date),
            self.color.to_hex(),
            self.bookmarked,
            self.toolbar_on,
            self.promo_lock,
            self.sort,
            self.ctx_pinned,
            self.ctx_pick,
            self.pop_closed,
            self.pop_coffee,
            self.pop_switch,
            theme::fixed(self.pop_slider, 2),
            self.alert_btn,
            self.alert_suppressed,
            self.open_panel,
            self.save_panel,
            self.share_state,
            self.uikit_page,
            self.uikit_tv_len,
            lab_hosting::made(),
            lab_hosting::freed(),
            lab_hosting::alive(),
            lab_hosting::placed(),
            lab_hosting::removed(),
            self.over_hits,
            self.under_switch,
            self.row_btn_hits,
            self.row_clicks,
            kb_inset,
            focused,
            token(&self.note),
            self.memo.chars().count(),
            self.memo.lines().count(),
            token(&self.kb_field),
            self.tap_clicks,
            self.drag_began,
            self.drag_moves,
            self.drag_ended,
            self.drag_dx,
            self.drag_dy,
            self.pad_zoom,
            self.right_clicks,
            self.haptics_fired,
            token(&self.pb_text),
            self.spring_ticks,
            self.spring_on,
            self.ax_hits
        )
    }

    /// The floating frame-rate pill, above the tab bar on the right, clear of every tab's own
    /// controls. It is a `canvas` — painted with every frame, so it shows what scrolling really does —
    /// and `.passthrough()`, so a touch or a `coffee tap` goes straight through it.
    fn fps_pill(&self, p: &Palette, bar_h: f32, kb: f32) -> Node {
        let ink = p.text;
        stack()
            .absolute()
            .right(16.0)
            .bottom(bar_h + 14.0 + kb)
            .w(150.0)
            .h(28.0)
            .passthrough()
            .key("fps-pill")
            .ax_hidden()
            .child(
                native::glass(999)
                    .key("fps-pill-glass")
                    .size_full()
                    .passthrough(),
            )
            .child(
                canvas(move |c, b| fps::paint_fps(c, b, ink))
                    .size_full()
                    .above_native()
                    .passthrough(),
            )
    }

    /// The tab bar: the system's own, a real `UITabBar` given the full width at the bottom of the
    /// window, so the Liquid Glass capsule, its lens and its press-and-hold scrub are UIKit's. The four
    /// `#tab-N` nodes over the capsule are only layout and VoiceOver: nothing of Coffee's is drawn
    /// above the bar, so a finger lands on UIKit's own item views.
    fn tab_bar(&self, safe: &Insets, width: f32) -> Node {
        let bar_h = tab_h(width, safe.bottom);
        let cap_w = if width >= 700.0 { 367.0 } else { (width - 42.0).max(200.0) };
        let cap_x = if width >= 700.0 { (width - cap_w) * 0.5 } else { 21.0 };
        let cap_h = if width >= 700.0 { 44.0 } else { 62.0 };
        let seg = cap_w / TABS.len() as f32;
        let mut bar = stack()
            .absolute()
            .left(0)
            .right(0)
            .bottom(0)
            .h(bar_h)
            .key("tab-bar")
            .ax_id("tab-bar")
            .label("Tabs")
            .child(
                native::tab_bar(&TAB_ITEMS, self.tab)
                    .key("native-tab-bar")
                    .ax_id("native-tab-bar")
                    .size_full()
                    .on_change(|this: &mut Barista, e, cx| {
                        let i = e.value as usize;
                        if i < TABS.len() && this.tab != i {
                            this.tab = i;
                            cx.haptic(Haptic::Selection);
                        }
                    }),
            );
        for (i, (_, name)) in TABS.iter().enumerate() {
            bar = bar.child(
                stack()
                    .key(format!("tab-{i}"))
                    .ax_id(format!("tab-{i}"))
                    .ax(Role::Button)
                    .ax_selected(self.tab == i)
                    .label(*name)
                    .absolute()
                    .left(cap_x + seg * i as f32)
                    .top(0)
                    .w(seg)
                    .h(cap_h)
                    .passthrough(),
            );
        }
        bar
    }
}

impl View for Barista {
    fn render(&mut self, cx: &mut Cx) -> Node {
        self.install_menus(cx);
        let dark = cx.is_dark();
        let p = palette(dark);
        let safe = self.safe(cx);
        let kb = cx.keyboard_inset();
        let width = cx.window_size().w;
        let t = if self.playing {
            self.started.elapsed().as_secs_f32()
        } else {
            self.frozen
        };
        let focused = cx.is_focused("note-input")
            || cx.is_focused("note-editor")
            || cx.is_focused("kb-native-field");
        let bar_h = tab_h(width, safe.bottom);
        let body = match self.tab {
            0 => self.feed(&p, dark, &safe, bar_h),
            1 => self.gallery(cx, &p, dark, &safe, bar_h),
            2 => self.lab(cx, &p, &safe, kb, bar_h),
            _ => self.playground(cx, &p, dark, &safe, t, bar_h),
        };
        if self.tab == 3 && self.playing {
            let me = cx.entity::<Barista>();
            cx.next_frame(&me);
        }
        if self.spring_ticks > 0 {
            self.spring_ticks -= 1;
            let me = cx.entity::<Barista>();
            cx.next_frame(&me);
        }
        let status = self.status(cx.frames(), cx.text_scale());
        let root = stack().size_full().bg(p.bg);
        root.on_key("cmd-[", |this: &mut Barista, _, cx| {
                if let Some(popover) = this.story_popover.take() {
                    cx.close_popover(popover);
                } else if let Some(popover) = this.hero_popover.take() {
                    cx.close_popover(popover);
                } else {
                    this.tab = 0;
                }
                cx.haptic(Haptic::Light);
            })
            .child(body)
            .child(self.tab_bar(&safe, width))
            .child(self.fps_pill(&p, bar_h, kb))
            .child(
                text(status)
                    .size(9)
                    .color(p.dim)
                    .absolute()
                    .left(2)
                    .top(2)
                    .w(1)
                    .h(1)
                    .opacity(0.0)
                    .ax_hidden()
                    .key("status")
                    .ax_id("status"),
            )
            .child(
                text(self.lab_status(kb, focused))
                    .size(9)
                    .color(p.dim)
                    .absolute()
                    .left(4)
                    .top(2)
                    .w(1)
                    .h(1)
                    .opacity(0.0)
                    .ax_hidden()
                    .key("lab-status")
                    .ax_id("lab-status"),
            )
    }
}

coffee::app!(|cx: &mut Cx| {
    lab_hosting::install_hooks();
    let app = cx.new(Barista::new());
    let _win = cx.window(Window::new("Barista").size(393, 852).transparent(), app);
});
