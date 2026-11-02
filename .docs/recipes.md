# Recipes

Each recipe is a complete program: paste it into `src/main.rs` and run `coffee dev`. The APIs are in
[reference.md](reference.md), the model in [guide.md](guide.md).

These are Mac programs unless they say otherwise. To run one view in a browser too, see
[web.md](web.md#your-own-app).

Text is white and 13 pt by default, and it doesn't inherit color or size from its
parents, so set them on the text node itself.

`button` comes with its own hover and pressed backgrounds (translucent white), and
they replace your `.bg(..)` while they apply. On a colored button, set your own:
`.bg(RED).hover(|n| n.bg(LIGHTER_RED))`.

1. [Master-detail with search and keyboard navigation](#1-master-detail-with-search-and-keyboard-navigation)
2. [A grid with hover-revealed buttons and a context menu](#2-a-grid-with-hover-revealed-buttons-and-a-context-menu)
3. [Loading data in the background](#3-loading-data-in-the-background)
4. [Messages from your own thread](#4-messages-from-your-own-thread)
5. [A child view with a timer](#5-a-child-view-with-a-timer)
6. [Files: open panel, drag and drop, the menu bar](#6-files-open-panel-drag-and-drop-the-menu-bar)
7. [An animated side panel](#7-an-animated-side-panel)
8. [A settings form with native controls](#8-a-settings-form-with-native-controls)
9. [Custom drawing: a line chart](#9-custom-drawing-a-line-chart)
10. [Window chrome: transparent titlebar, vibrancy, tabs](#10-window-chrome-transparent-titlebar-vibrancy-tabs)
11. [A modal dialog over the content](#11-a-modal-dialog-over-the-content)
12. [Several windows, opened and closed at runtime](#12-several-windows-opened-and-closed-at-runtime)
13. [Something still moving: re-render every frame](#13-something-still-moving-re-render-every-frame)
14. [A file list: select on press, type to select, modifier-aware rows](#14-a-file-list-select-on-press-type-to-select-modifier-aware-rows)
15. [Dragging between targets, spring-loading, and bands that scroll as one](#15-dragging-between-targets-spring-loading-and-bands-that-scroll-as-one)
16. [Real AppKit controls in a list](#16-real-appkit-controls-in-a-list)
17. [Hold a key for a temporary tool](#17-hold-a-key-for-a-temporary-tool)
18. [Rename in place: commit on Enter or when focus leaves](#18-rename-in-place-commit-on-enter-or-when-focus-leaves)
19. [A document with unsaved changes](#19-a-document-with-unsaved-changes)
20. [Copy and paste your own format](#20-copy-and-paste-your-own-format)
21. [Vector drawing: curves, dashes and a fill with a hole](#21-vector-drawing-curves-dashes-and-a-fill-with-a-hole)
22. [Icons and tiles: a tinted PDF, and parts of a picture in a canvas](#22-icons-and-tiles-a-tinted-pdf-and-parts-of-a-picture-in-a-canvas)
23. [A colour picker's fields: stacked gradients](#23-a-colour-pickers-fields-stacked-gradients)
24. [A tool menu: titles that follow state, icons, ⌥ variants, and a pop-up button](#24-a-tool-menu-titles-that-follow-state-icons--variants-and-a-pop-up-button)
25. [Custom controls VoiceOver understands](#25-custom-controls-voiceover-understands)
26. [A popover with a field and a Done button](#26-a-popover-with-a-field-and-a-done-button)
27. [A test that drives the app in process](#27-a-test-that-drives-the-app-in-process)
28. [A phone screen: safe areas, a system tab bar and haptics](#28-a-phone-screen-safe-areas-a-system-tab-bar-and-haptics)
29. [A keyboard-avoiding form with live native search](#29-a-keyboard-avoiding-form-with-live-native-search)
30. [A sheet, a context menu, the share sheet and swipe-back](#30-a-sheet-a-context-menu-the-share-sheet-and-swipe-back)
31. [Fetch a URL and download a file](#31-fetch-a-url-and-download-a-file)
32. [Store a secret in the Keychain](#32-store-a-secret-in-the-keychain)
33. [Hot updates: hold while busy and hear a failure](#33-hot-updates-hold-while-busy-and-hear-a-failure)
34. [Hash a file and verify a signature](#34-hash-a-file-and-verify-a-signature)
35. [A menu bar item with a native menu](#35-a-menu-bar-item-with-a-native-menu)
36. [A menu bar item with a panel](#36-a-menu-bar-item-with-a-panel)
37. [Open a WebSocket and echo messages](#37-open-a-websocket-and-echo-messages)
38. [Open at login, and a Dock icon only while a window is up](#38-open-at-login-and-a-dock-icon-only-while-a-window-is-up)
39. [Read and write JSON](#39-read-and-write-json)
40. [Signed updates with first-frame state](#40-signed-updates-with-first-frame-state)
41. [A list reordered by dragging](#41-a-list-reordered-by-dragging)
42. [A card and a seal that come out of a blur](#42-a-card-and-a-seal-that-come-out-of-a-blur)
43. [A spinner](#43-a-spinner)
44. [A floating panel, and an app that outlives its windows](#44-a-floating-panel-and-an-app-that-outlives-its-windows)

## 1. Master-detail with search and keyboard navigation

This shows a searchable list where the arrow keys move the selection and keep it in
view, plus a detail pane. The key bindings sit on the root: with nothing focused the
root gets keys, and a focused search field passes up, down and escape on to it.

```rust
use coffee::*;

const ROW_H: f32 = 32.0;
const SEARCH_H: f32 = 44.0;

struct Notes {
    notes: Vec<(String, String)>, // (title, body)
    query: String,
    visible: Vec<usize>,     // indices into `notes` matching `query`
    selected: Option<usize>, // a position in `visible`
}

impl Notes {
    fn refilter(&mut self) {
        let q = self.query.to_lowercase();
        self.visible = (0..self.notes.len()).filter(|&i| self.notes[i].0.to_lowercase().contains(&q)).collect();
        self.selected = None;
    }

    fn select(&mut self, pos: usize, cx: &mut Cx) {
        if self.visible.is_empty() {
            return;
        }
        let pos = pos.min(self.visible.len() - 1);
        self.selected = Some(pos);
        // Scroll as little as possible to show the row.
        let (top, bottom) = (pos as f32 * ROW_H, (pos + 1) as f32 * ROW_H);
        let height = cx.window_size().h - SEARCH_H;
        let y = cx.scroll_offset("rows").y;
        if top < y {
            cx.scroll_to("rows", pt(0.0, top), false);
        } else if bottom > y + height {
            cx.scroll_to("rows", pt(0.0, bottom - height), false);
        }
    }

    fn step(&mut self, delta: isize, cx: &mut Cx) {
        let next = self.selected.map_or(0, |p| (p as isize + delta).max(0) as usize);
        self.select(next, cx);
    }

    fn sidebar(&self) -> Node {
        col()
            .w(280)
            .h_full()
            .border_r(1, rgb(0x38383a))
            .child(
                row().h(SEARCH_H).px(10).items_center().child(
                    input(&self.query)
                        .key("search")
                        .placeholder("Search")
                        .grow()
                        .px(8)
                        .py(5)
                        .rounded(6)
                        .bg(rgb(0x2c2c2e))
                        .on_change(|this: &mut Notes, e, _| {
                            this.query = e.text.to_string();
                            this.refilter();
                        }),
                ),
            )
            .child(
                list(self.visible.len())
                    .key("rows")
                    .grow()
                    .item_height(ROW_H)
                    .item(|this: &Notes, pos| {
                        let (title, _) = &this.notes[this.visible[pos]];
                        row()
                            .h(ROW_H)
                            .px(12)
                            .items_center()
                            .when(this.selected == Some(pos), |n| n.bg(rgb(0x0a84ff)))
                            .hover(|n| n.bg(rgb(0x3a3a3c)))
                            .child(text(title).truncate())
                            .on_click(move |this: &mut Notes, _, cx| this.select(pos, cx))
                    }),
            )
    }

    fn detail(&self) -> Node {
        let Some(pos) = self.selected else {
            return col().grow().items_center().justify_center().child(text("No note selected").color(rgb(0x8e8e93)));
        };
        let (title, body) = &self.notes[self.visible[pos]];
        col()
            .grow()
            .p(24)
            .gap(10)
            .child(text(title).size(22).bold())
            .child(text(body).color(rgb(0xc7c7cc)).line_height(1.4))
    }
}

impl View for Notes {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        row()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .on_key("cmd-f", |_: &mut Notes, _, cx| cx.focus("search"))
            .on_key("down", |this: &mut Notes, _, cx| this.step(1, cx))
            .on_key("up", |this: &mut Notes, _, cx| this.step(-1, cx))
            .on_key("escape", |this: &mut Notes, _, cx| {
                this.selected = None;
                cx.blur();
            })
            .child(self.sidebar())
            .child(self.detail())
    }
}

coffee::app!(|cx| {
    let notes = (1..=500).map(|i| (format!("Note {i}"), format!("This is the body of note {i}."))).collect();
    let mut app = Notes { notes, query: String::new(), visible: Vec::new(), selected: None };
    app.refilter();
    let app = cx.new(app);
    cx.window(Window::new("Notes").size(900, 600), app);
});
```

## 2. A grid with hover-revealed buttons and a context menu

`.hover(..)` restyles the hovered node itself. To show a child only while its card
is hovered, keep track of the hovered card in state with `on_hover`.

```rust
use coffee::*;

struct Gallery {
    names: Vec<String>,
    starred: Vec<bool>,
    hovered: Option<usize>,
}

impl Gallery {
    fn toggle(&mut self, i: usize) {
        self.starred[i] ^= true;
    }

    fn card(&self, i: usize) -> Node {
        let starred = self.starred[i];
        let star = (starred || self.hovered == Some(i)).then(|| {
            button(symbol(if starred { "star.fill" } else { "star" }).size(14).color(rgb(0xffd60a)))
                .absolute()
                .top(8)
                .right(8)
                .p(6)
                .rounded(6)
                .label(if starred { "Unstar" } else { "Star" })
                .on_click(move |this: &mut Gallery, _, _| this.toggle(i))
        });
        stack()
            .size_full()
            .rounded(10)
            .bg(rgb(0x2c2c2e))
            .hover(|n| n.bg(rgb(0x3a3a3c)))
            .child(col().size_full().items_center().justify_center().child(text(&self.names[i])))
            .child(star)
            .on_hover(move |this: &mut Gallery, e, _| {
                if e.value > 0.5 {
                    this.hovered = Some(i);
                } else if this.hovered == Some(i) {
                    this.hovered = None;
                }
            })
            .on_right_click(move |this: &mut Gallery, _, cx| {
                let label = if this.starred[i] { "Unstar" } else { "Star" };
                cx.context_menu(Menu::new("").action(label, move |this: &mut Gallery, _, _| this.toggle(i)));
            })
    }
}

impl View for Gallery {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let count = self.starred.iter().filter(|&&s| s).count();
        col()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .child(row().h(40).px(16).items_center().child(text(format!("{count} starred")).color(rgb(0x8e8e93))))
            .child(
                masonry(self.names.len())
                    .key("grid")
                    .grow()
                    .p(16)
                    .gap(12)
                    .column_width(180)
                    .item_height(130)
                    .item(|this: &Gallery, i| this.card(i)),
            )
    }
}

coffee::app!(|cx| {
    let names: Vec<String> = (1..=2000).map(|i| format!("Item {i}")).collect();
    let starred = vec![false; names.len()];
    let app = cx.new(Gallery { names, starred, hovered: None });
    cx.window(Window::new("Gallery").size(1000, 700), app);
});
```

### Start a detail read before the click (macOS)

With `features = ["preheat"]` on the `instant-coffee` dependency, split the read from opening the page:

    row.key(id)
        .on_preload(move |this: &mut Library, e, cx| match e.phase {
            Phase::Began => this.load_ahead(id, cx), // e.value is confidence
            _ => this.stop_loading(id),             // Phase::Cancelled
        })
        .on_click(move |this: &mut Library, _, cx| this.open(id, cx))

Call `cx.preloaded(id)` on success or failure. Stop only work that no click has taken over. `open` takes a
cached result, joins an unfinished load or starts one. Never preload play, buy, delete, mark as read or
sign out: **reads only**.

## 3. Loading data in the background

`cx.spawn` runs work off the main thread and hands the result back to the view.
`cx.entity()` is the view's own handle, for anything that calls it back later:
`spawn`, timers, the open panel.

```rust
use coffee::*;

struct Files {
    dir: String,
    names: Option<Result<Vec<String>, String>>, // None while loading
}

impl Files {
    fn load(&mut self, cx: &mut Cx) {
        self.names = None;
        let dir = self.dir.clone();
        cx.spawn(&cx.entity(), move || read_names(&dir), |this: &mut Files, result, _| this.names = Some(result));
    }
}

fn read_names(dir: &str) -> Result<Vec<String>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{dir}: {e}"))?;
    let mut names: Vec<String> = entries.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    Ok(names)
}

impl View for Files {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let body = match &self.names {
            None => col().grow().items_center().justify_center().child(text("Loading…").color(rgb(0x8e8e93))),
            Some(Err(e)) => col().grow().items_center().justify_center().child(text(e).color(rgb(0xff453a))),
            Some(Ok(names)) => list(names.len())
                .key("files")
                .grow()
                .item_height(26)
                .item(|this: &Files, i| {
                    let Some(Ok(names)) = &this.names else { return row() };
                    row().h(26).px(14).items_center().child(text(&names[i]).truncate())
                }),
        };
        col()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .child(
                row()
                    .h(44)
                    .px(14)
                    .gap(10)
                    .items_center()
                    .child(text(&self.dir).bold().grow().truncate())
                    .child(
                        button(text("Reload"))
                            .px(10)
                            .py(4)
                            .rounded(6)
                            .bg(rgb(0x3a3a3c))
                            .hover(|n| n.bg(rgb(0x48484a)))
                            .on_click(|this: &mut Files, _, cx| this.load(cx)),
                    ),
            )
            .child(body)
    }
}

coffee::app!(|cx| {
    let dir = std::env::var("HOME").unwrap_or_else(|_| "/".into());
    let files = cx.new(Files { dir, names: None });
    files.update(cx, |this, cx| this.load(cx));
    cx.window(Window::new("Files").size(600, 700), files);
});
```

## 4. Messages from your own thread

A `channel` works from any thread, and even before `run`. `cx.on_message` delivers
each message to the view on the main thread, in order. A thread that would run for as long as the
app stops once `tx.is_closed()`: the view is gone, or a hot update replaced this build.

```rust
use coffee::*;
use std::time::Duration;

struct Progress {
    done: u32,
    total: u32,
}

impl View for Progress {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let frac = self.done as f32 / self.total as f32;
        col()
            .size_full()
            .p(40)
            .gap(12)
            .justify_center()
            .bg(rgb(0x1c1c1e))
            .child(text(format!("Processed {} of {}", self.done, self.total)))
            .child(
                row()
                    .h(8)
                    .w_full()
                    .rounded_full()
                    .bg(rgb(0x3a3a3c))
                    .clip()
                    .child(row().h_full().w_frac(frac).bg(rgb(0x30d158)).transition(Spring::SNAPPY).key("bar")),
            )
    }
}

coffee::app!(|cx| {
    let (tx, rx) = channel::<u32>();
    std::thread::spawn(move || {
        for i in 1..=50 {
            std::thread::sleep(Duration::from_millis(60));
            if tx.is_closed() {
                return;
            }
            tx.send(i);
        }
    });
    let app = cx.new(Progress { done: 0, total: 50 });
    cx.on_message(&app, rx, |this: &mut Progress, n, _| this.done = n);
    cx.window(Window::new("Progress").size(500, 200), app);
});
```

## 5. A child view with a timer

Something that updates on its own schedule belongs in its own view, so its ticks
re-render only that view. The `Timer` stops when dropped, so store it.

```rust
use coffee::*;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

struct Clock {
    secs: u64,
    _timer: Option<Timer>,
}

impl Clock {
    fn now() -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
    }
}

impl View for Clock {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let s = self.secs % 86_400;
        text(format!("{:02}:{:02}:{:02} UTC", s / 3600, s / 60 % 60, s % 60)).mono().size(28)
    }
}

struct Dashboard {
    clock: Entity<Clock>,
}

impl View for Dashboard {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col()
            .size_full()
            .items_center()
            .justify_center()
            .gap(8)
            .bg(rgb(0x1c1c1e))
            .child(text("Dashboard").color(rgb(0x8e8e93)))
            .child(view(&self.clock))
    }
}

coffee::app!(|cx| {
    let clock = cx.new(Clock { secs: Clock::now(), _timer: None });
    let timer = cx.every(Duration::from_secs(1), &clock, |c: &mut Clock, _| c.secs = Clock::now());
    clock.update(cx, |c, _| c._timer = Some(timer));
    let app = cx.new(Dashboard { clock });
    cx.window(Window::new("Clock").size(400, 240), app);
});
```

## 6. Files: open panel, drag and drop, the menu bar

```rust
use coffee::*;
use std::path::PathBuf;

struct Inbox {
    paths: Vec<PathBuf>,
    newest_first: bool,
    query: String,
}

impl Inbox {
    /// The files whose names have what's typed in the toolbar's search field.
    fn found(&self) -> impl Iterator<Item = &PathBuf> {
        self.paths.iter().filter(|p| p.to_string_lossy().to_lowercase().contains(&self.query))
    }

    fn pick(&mut self, cx: &mut Cx) {
        cx.open_panel(OpenPanel::files().multiple().prompt("Add"), &cx.entity(), |this: &mut Inbox, e, _| {
            this.paths.extend(e.paths.iter().cloned());
        });
    }
}

impl View for Inbox {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let empty = self.paths.is_empty().then(|| {
            col().grow().items_center().justify_center().child(text("Drop files here, or press ⌘O").color(rgb(0x8e8e93)))
        });
        col()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .on_drop(|this: &mut Inbox, e, _| this.paths.extend(e.paths.iter().cloned()))
            .on_key("cmd-f", |_: &mut Inbox, _, cx| cx.focus_toolbar_search(cx.this_window(), "find"))
            .child(empty)
            .child((!self.paths.is_empty()).then(|| {
                list(self.found().count()).key("paths").grow().item_height(28).item(|this: &Inbox, i| {
                    row()
                        .h(28)
                        .px(14)
                        .gap(8)
                        .items_center()
                        .child(symbol("doc").size(13).color(rgb(0x8e8e93)))
                        .child(this.found().nth(i).map(|p| text(p.display()).truncate()))
                })
            }))
    }
}

// Given as functions, the menus and toolbar are built again with the new code after each
// `coffee dev` patch, so editing a title shows without a restart.
fn menus(inbox: &Entity<Inbox>, _cx: &mut Cx) -> Vec<Menu> {
    vec![
        Menu::app(),
        Menu::new("File")
            .item("Add Files…", "cmd-o", inbox, |this: &mut Inbox, _, cx| this.pick(cx))
            .separator()
            .item("Clear", "shift-cmd-k", inbox, |this: &mut Inbox, _, _| this.paths.clear())
            .enabled(inbox, |this: &Inbox| !this.paths.is_empty()),
        Menu::new("View")
            .item("Newest First", "", inbox, |this: &mut Inbox, _, _| this.newest_first = true)
            .checked(inbox, |this: &Inbox| this.newest_first)
            .item("Oldest First", "", inbox, |this: &mut Inbox, _, _| this.newest_first = false)
            .checked(inbox, |this: &Inbox| !this.newest_first),
        Menu::edit(),
        Menu::window(),
    ]
}

fn toolbar(inbox: &Entity<Inbox>, _cx: &mut Cx) -> Toolbar {
    Toolbar::new()
        .flexible_space()
        .item("add", "plus", "Add Files", inbox, |this: &mut Inbox, _, cx| this.pick(cx))
        .item("sort", "arrow.up.arrow.down", "Sort", inbox, |this: &mut Inbox, _, _| this.newest_first ^= true)
        .selected(inbox, |this: &Inbox| !this.newest_first)
        .enabled(inbox, |this: &Inbox| this.paths.len() > 1)
        .search("find", "Search", 200.0, inbox, |this: &mut Inbox, e, _| this.query = e.text.to_lowercase())
}

coffee::app!(|cx| {
    let inbox = cx.new(Inbox { paths: Vec::new(), newest_first: true, query: String::new() });
    cx.menus_from(&inbox, menus);
    let window = cx.window(Window::new("Inbox").size(700, 500).transparent_titlebar(), inbox);
    cx.toolbar_from(window, &inbox, toolbar);
});
```

## 7. An animated side panel

When a style value changes on a keyed node with `.transition(..)`, it animates to the
new value. Here it's the panel's width, and the content next to it reflows each frame.

```rust
use coffee::*;

struct Editor {
    inspector: bool,
}

impl View for Editor {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let width = if self.inspector { 280.0 } else { 0.0 };
        row()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .on_key("cmd-i", |this: &mut Editor, _, _| this.inspector ^= true)
            .child(
                col().grow().items_center().justify_center().gap(12).child(text("Document")).child(
                    button(text(if self.inspector { "Hide Inspector" } else { "Show Inspector" }))
                        .px(12)
                        .py(6)
                        .rounded(6)
                        .bg(rgb(0x3a3a3c))
                        .hover(|n| n.bg(rgb(0x48484a)))
                        .on_click(|this: &mut Editor, _, _| this.inspector ^= true),
                ),
            )
            .child(
                col()
                    .key("inspector")
                    .w(width)
                    .h_full()
                    .clip()
                    .bg(rgb(0x2c2c2e))
                    .transition(Spring::SNAPPY)
                    .child(col().w(280).p(16).gap(8).child(text("Inspector").bold()).child(text("Properties go here"))),
            )
    }
}

coffee::app!(|cx| {
    let app = cx.new(Editor { inspector: true });
    cx.window(Window::new("Editor").size(900, 600), app);
});
```

## 8. A settings form with native controls

`native::switch`, `native::slider`, `native::checkbox`, `native::radio`, `native::button`,
`native::popup` and `native::field` are real AppKit controls, and the same calls draw UIKit controls
on a phone. A radio group is yours: set each radio's `on` from one
value. A pop-up can have section headers and separators among its rows (`native::popup_items`), and
a row can show an SF Symbol before its title (`native::PopupItem::SymbolRow`); its
index counts only the rows. A native field sends its text when the user commits it, and a
`stepping_field` also sends ↑ / ↓ as a step: the number, how it is formatted, and its limits are yours.
`native::secure_field` is the password field, `native::date_picker` a calendar day as `"YYYY-MM-DD"`,
`native::color_well` a system colour whose `e.text` is `#rrggbb` (parsed here with `Color::parse_hex`),
`native::stepper` a stepper inside a range and `native::progress` a determinate bar.
`native::large_search_field` is the search field at the large control size, drawn as on a sidebar's glass, `native::sidebar_glass()`
the system's sidebar material behind Coffee's drawing, and
`native::tab_bar(&[("Feed", "newspaper.fill"), ("Lab", "")], 0)` is the system's own tab bar
([recipe 28](#28-a-phone-screen-safe-areas-a-system-tab-bar-and-haptics)).
Use `input` for a single line of text in Coffee's own style and `editor` for several lines. Every input needs a `.key`.

```rust
use coffee::*;

struct Settings {
    name: String,
    bio: String,
    notifications: bool,
    volume: f32,
    theme: usize,
    tabs: bool,
    place: usize,
    order: usize,
    nudge: f32,
    password: String,
    due: String,
    accent: Color,
    copies: f32,
}

impl Settings {
    fn new() -> Settings {
        Settings {
            name: String::new(),
            bio: String::new(),
            notifications: true,
            volume: 0.5,
            theme: 0,
            tabs: true,
            place: 0,
            order: 1,
            nudge: 1.0,
            password: String::new(),
            due: "2027-05-14".to_string(),
            accent: rgb(0xff5500),
            copies: 3.0,
        }
    }
}

fn field(label: &str, control: Node) -> Node {
    row().gap(12).items_center().child(text(label).w(120).color(rgb(0x8e8e93))).child(control)
}

impl View for Settings {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col()
            .size_full()
            .p(24)
            .gap(16)
            .bg(rgb(0x1c1c1e))
            .child(field(
                "Name",
                input(&self.name)
                    .key("name")
                    .placeholder("Your name")
                    .w(260)
                    .px(8)
                    .py(5)
                    .rounded(6)
                    .bg(rgb(0x2c2c2e))
                    .on_change(|this: &mut Settings, e, _| this.name = e.text.to_string()),
            ))
            .child(field(
                "Bio",
                editor(&self.bio)
                    .key("bio")
                    .w(260)
                    .h(80)
                    .p(8)
                    .rounded(6)
                    .bg(rgb(0x2c2c2e))
                    .on_change(|this: &mut Settings, e, _| this.bio = e.text.to_string()),
            ))
            .child(field(
                "Password",
                native::secure_field(&self.password).key("password").w(260).on_change(|this: &mut Settings, e, _| this.password = e.text.to_string()),
            ))
            .child(field(
                "Notifications",
                native::switch(self.notifications).key("notify").on_change(|this: &mut Settings, e, _| this.notifications = e.value > 0.5),
            ))
            .child(field(
                "Volume",
                row()
                    .gap(8)
                    .items_center()
                    .child(
                        native::slider(self.volume, 0.0..=1.0)
                            .key("volume")
                            .w(200)
                            .on_change(|this: &mut Settings, e, _| this.volume = e.value),
                    )
                    .child(text(format!("{:.0}%", self.volume * 100.0)).w(40)),
            ))
            .child(field(
                "Appearance",
                native::popup(&["System Default", "Light Mode", "Dark Mode"], self.theme)
                    .key("theme")
                    .w(170)
                    .on_change(|this: &mut Settings, e, _| this.theme = e.value as usize),
            ))
            .child(field(
                "Order",
                native::popup_items(
                    &[
                        native::PopupItem::Header("Layer list"),
                        native::PopupItem::Row("Top to bottom"),
                        native::PopupItem::Row("Bottom to top"),
                        native::PopupItem::Separator,
                        native::PopupItem::Header("Canvas"),
                        native::PopupItem::Row("Left to right"),
                    ],
                    self.order,
                )
                .key("order")
                .w(170)
                .on_change(|this: &mut Settings, e, _| this.order = e.value as usize),
            ))
            .child(field(
                "Nudge",
                native::stepping_field(&format!("{}", self.nudge)).key("nudge").w(60).on_change(|this: &mut Settings, e, _| {
                    // A commit has `e.value == 0.0` and the typed text; a step has ±1 or ±10 and the text as it stands.
                    let shown = e.text.trim().parse::<f32>().unwrap_or(this.nudge);
                    this.nudge = (shown + e.value).max(1.0).round();
                }),
            ))
            .child(field(
                "Tabs",
                native::checkbox("Open documents in tabs", self.tabs).key("tabs").on_change(|this: &mut Settings, e, _| this.tabs = e.value > 0.5),
            ))
            .child(field(
                "Save to",
                col().gap(6).child(place(self.place, 0, "Your Mac")).child(place(self.place, 1, "iCloud")),
            ))
            .child(field(
                "Due",
                native::date_picker(&self.due).key("due").w(140).on_change(|this: &mut Settings, e, _| this.due = e.text.to_string()),
            ))
            .child(field(
                "Accent",
                row()
                    .gap(10)
                    .items_center()
                    .child(
                        native::color_well(self.accent).key("accent").on_change(|this: &mut Settings, e, _| {
                            this.accent = Color::parse_hex(e.text).unwrap_or(this.accent)
                        }),
                    )
                    .child(text(self.accent.to_hex()).color(rgb(0x8e8e93))),
            ))
            .child(field(
                "Copies",
                row()
                    .gap(10)
                    .items_center()
                    .child(
                        native::stepper(self.copies, 1.0..=10.0, 1.0)
                            .key("copies")
                            .on_change(|this: &mut Settings, e, _| this.copies = e.value),
                    )
                    .child(native::progress(self.copies / 10.0).w(200)),
            ))
            .child(native::button("Reset").key("reset").on_change(|this: &mut Settings, _, _| *this = Settings::new()))
    }
}

fn place(chosen: usize, i: usize, title: &str) -> Node {
    native::radio(title, chosen == i).key(format!("place{i}")).on_change(move |this: &mut Settings, _, _| this.place = i)
}

coffee::app!(|cx| {
    let app = cx.new(Settings::new());
    cx.window(Window::new("Settings").size(560, 760), app);
});
```

## 9. Custom drawing: a line chart

A `canvas` gets window coordinates, so place everything relative to `bounds`. The
closure runs every time the canvas is painted, so move a copy of the data into it.

```rust
use coffee::*;

struct Chart {
    values: Vec<f32>,
}

impl View for Chart {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let values = self.values.clone();
        let max = values.iter().cloned().fold(f32::MIN, f32::max);
        col()
            .size_full()
            .p(20)
            .gap(10)
            .bg(rgb(0x1c1c1e))
            .child(text(format!("{} points, max {max:.1}", values.len())).color(rgb(0x8e8e93)))
            .child(
                canvas(move |c, b| {
                    c.rounded(b, 8.0, rgb(0x2c2c2e));
                    let step = b.w / (values.len() - 1) as f32;
                    let points: Vec<Point> =
                        values.iter().enumerate().map(|(i, v)| pt(b.x + i as f32 * step, b.y + b.h - v / max * (b.h - 16.0) - 8.0)).collect();
                    c.polyline(&points, 2.0, rgb(0x0a84ff));
                    for p in &points {
                        c.circle(*p, 3.0, rgb(0x0a84ff));
                    }
                })
                .grow(),
            )
            .child(
                button(text("Add point"))
                    .self_start()
                    .px(12)
                    .py(6)
                    .rounded(6)
                    .bg(rgb(0x3a3a3c))
                    .hover(|n| n.bg(rgb(0x48484a)))
                    .on_click(|this: &mut Chart, _, _| {
                        let next = this.values.len() as f32;
                        this.values.push(5.0 + (next * 0.9).sin() * 4.0 + next * 0.2);
                    }),
            )
    }
}

coffee::app!(|cx| {
    let values = (0..20).map(|i| 5.0 + (i as f32 * 0.9).sin() * 4.0 + i as f32 * 0.2).collect();
    let app = cx.new(Chart { values });
    cx.window(Window::new("Chart").size(700, 420), app);
});
```

## 10. Window chrome: transparent titlebar, vibrancy, tabs

With a transparent titlebar the content runs to the top edge. Mark your toolbar
`.titlebar_drag()` so dragging it moves the window, and leave room for the traffic
lights. With vibrancy the desktop shows through anything painted with alpha, and a
`.plus_lighter()` color, here the hover of a tab, brightens it instead of covering it.

```rust
use coffee::*;

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    General,
    Advanced,
}

struct Prefs {
    tab: Tab,
}

fn tab(label: &str, this_tab: Tab, current: Tab) -> Node {
    button(text(label).size(12).when(this_tab == current, |n| n.color(Color::BLACK)))
        .px(12)
        .py(4)
        .rounded(6)
        .hover(|n| n.bg(rgba(0xffffff1a).plus_lighter()))
        .when(this_tab == current, |n| n.bg(Color::WHITE).hover(|n| n.bg(Color::WHITE)))
        .on_click(move |this: &mut Prefs, _, _| this.tab = this_tab)
}

impl View for Prefs {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let toolbar = row()
            .h(52)
            .pl(84) // room for the traffic lights
            .pr(16)
            .gap(4)
            .items_center()
            .titlebar_drag()
            .child(tab("General", Tab::General, self.tab))
            .child(tab("Advanced", Tab::Advanced, self.tab));
        let body = match self.tab {
            Tab::General => text("General settings"),
            Tab::Advanced => text("Advanced settings"),
        };
        col()
            .size_full()
            .bg(rgba(0x1e1e21b8))
            .child(toolbar)
            .child(col().grow().items_center().justify_center().child(body))
    }
}

coffee::app!(|cx| {
    let app = cx.new(Prefs { tab: Tab::General });
    let window = Window::new("Preferences").size(600, 400).transparent_titlebar().traffic_lights(20, 18).vibrancy(Material::Sidebar);
    cx.window(window, app);
});
```

## 11. A modal dialog over the content

An absolute child with `inset(0)` covers its parent. Put the dialog in a `stack` over
the content, and handle escape on the root so it closes from anywhere.

```rust
use coffee::*;

struct Doc {
    items: Vec<String>,
    confirm_delete: Option<usize>,
}

impl Doc {
    fn dialog(&self, i: usize) -> Node {
        col()
            .absolute()
            .inset(0)
            .bg(rgba(0x00000099))
            .items_center()
            .justify_center()
            .on_click(|this: &mut Doc, _, _| this.confirm_delete = None) // click outside to cancel
            .child(
                col()
                    .w(320)
                    .p(20)
                    .gap(14)
                    .rounded(12)
                    .bg(rgb(0x2c2c2e))
                    .shadow(Shadow::FLOAT)
                    .on_click(|_: &mut Doc, _, _| {}) // clicks inside don't reach the backdrop
                    .child(text(format!("Delete “{}”?", self.items[i])).bold())
                    .child(text("This can't be undone.").color(rgb(0x8e8e93)))
                    .child(
                        row()
                            .gap(8)
                            .justify_end()
                            .child(
                                button(text("Cancel"))
                                    .px(12)
                                    .py(6)
                                    .rounded(6)
                                    .bg(rgb(0x3a3a3c))
                                    .hover(|n| n.bg(rgb(0x48484a)))
                                    .on_click(|this: &mut Doc, _, _| this.confirm_delete = None),
                            )
                            .child(
                                button(text("Delete"))
                                    .px(12)
                                    .py(6)
                                    .rounded(6)
                                    .bg(rgb(0xff453a))
                                    .hover(|n| n.bg(rgb(0xff6961)))
                                    .on_click(move |this: &mut Doc, _, _| {
                                        this.items.remove(i);
                                        this.confirm_delete = None;
                                    }),
                            ),
                    ),
            )
    }
}

impl View for Doc {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let rows = self.items.iter().enumerate().map(|(i, name)| {
            row()
                .h(36)
                .px(16)
                .items_center()
                .border_b(1, rgb(0x38383a))
                .child(text(name).grow())
                .child(symbol("trash").size(13).color(rgb(0xff453a)).label("Delete").on_click(move |this: &mut Doc, _, _| this.confirm_delete = Some(i)))
        });
        stack()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .on_key("escape", |this: &mut Doc, _, _| this.confirm_delete = None)
            .child(col().size_full().children(rows))
            .child(self.confirm_delete.map(|i| self.dialog(i)))
    }
}

coffee::app!(|cx| {
    let items = ["Report.pdf", "Notes.txt", "Photo.jpg", "Budget.xlsx"].map(String::from).to_vec();
    let app = cx.new(Doc { items, confirm_delete: None });
    cx.window(Window::new("Documents").size(500, 360), app);
});
```

## 12. Several windows, opened and closed at runtime

The first window opens document windows, each with its own root view. They all use the
same keys, and each gets its own text and scroll position. A document closes itself
from its own handler, and the library hears about it through `on_window_closed`. The
titles live in an entity that isn't a view, so every window reads it and re-renders
when it changes, and it outlives them all.

```rust
use coffee::*;

struct Titles(Vec<String>);

struct Document {
    index: usize,
    titles: Entity<Titles>,
    body: String,
}

impl View for Document {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let title = self.titles.read(cx).0[self.index].clone();
        col()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .p(16)
            .gap(10)
            .on_key("cmd-w", |_: &mut Document, _, cx| cx.close_window(cx.this_window()))
            .child(text(title).size(18).bold())
            .child(input(&self.body).key("body").p(6).bg(rgb(0x2c2c2e)).placeholder("Notes").on_change(|this: &mut Document, e, _| this.body = e.text.to_string()))
            .child(list(500).key("lines").grow().item_height(24).item(|_: &Document, i| text(format!("Line {i}"))))
    }
}

struct Library {
    titles: Entity<Titles>,
    open: usize,
    opened: usize,
}

impl Library {
    fn open_document(&mut self, cx: &mut Cx) {
        let (index, titles) = (self.opened % 3, self.titles);
        self.opened += 1;
        self.open += 1;
        let document = cx.new(Document { index, titles, body: String::new() });
        let at = 40 * self.opened as i32;
        let id = cx.window(Window::new("Document").size(420, 360).position(400 + at, 60 + at), document);
        cx.on_window_closed(id, &cx.entity(), |this: &mut Library, _| this.open -= 1);
    }
}

impl View for Library {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .p(16)
            .gap(10)
            .child(text(format!("{} open", self.open)))
            .child(button(text("New document")).p(8).on_click(|this: &mut Library, _, cx| this.open_document(cx)))
            .child(button(text("Rename the first")).p(8).on_click(|this: &mut Library, _, cx| {
                this.titles.update(cx, |t, _| t.0[0].push('!'));
            }))
    }
}

coffee::app!(|cx| {
    let titles = cx.new(Titles(vec!["Letter".into(), "Budget".into(), "Plan".into()]));
    let library = cx.new(Library { titles, open: 0, opened: 0 });
    cx.window(Window::new("Library").size(300, 240).position(40, 60), library);
});
```

## 13. Something still moving: re-render every frame

`.transition(..)` animates style values with no code, so reach for it first. For
anything else that changes with time (a value computed from the clock, a canvas),
ask for the next frame from render while it moves, and stop asking when it settles.
The display link pauses again, so nothing runs while it's at rest.

```rust
use coffee::*;
use std::time::Instant;

struct Fader {
    started: Option<Instant>,
}

impl View for Fader {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let t = self.started.map_or(1.0, |s| (s.elapsed().as_secs_f32() / 2.0).min(1.0));
        if t < 1.0 {
            cx.next_frame(&cx.entity::<Fader>());
        }
        let hue = t;
        col()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .p(16)
            .gap(10)
            .child(button(text("Run")).p(8).on_click(|this: &mut Fader, _, _| this.started = Some(Instant::now())))
            .child(canvas(move |c, b| {
                c.rect(Rect::new(b.x, b.y, b.w * hue, b.h), rgb(0x0a84ff));
            }).grow())
    }
}

coffee::app!(|cx| {
    let fader = cx.new(Fader { started: None });
    cx.window(Window::new("Fader").size(420, 200), fader);
});
```

## 14. A file list: select on press, type to select, modifier-aware rows

A row selects as the button goes down, with `on_press`, and the double-click still arrives
as a click. Keys the list has no chord for go to `on_any_key`, which builds a type-to-select
prefix. The status line reads `cx.mods()`, so it updates as option goes down and up.
`coffee::text_width` works in the item builder, which has no `Cx`.

```rust
use coffee::*;

const NAMES: [&str; 6] = ["Applications", "Desktop", "Documents", "Downloads", "Movies", "Music"];

struct Files {
    selected: usize,
    opened: Option<usize>,
    typed: String,
}

impl Files {
    fn row(&self, i: usize) -> Node {
        let selected = self.selected == i;
        let name = NAMES[i];
        // Rows scrolled in by a fling are built without a render, so no Cx here.
        let width = text_width(name, 13.0, 400, Font::SYSTEM);
        row()
            .h(24)
            .px(8)
            .gap(8)
            .items_center()
            .when(selected, |n| n.bg(rgb(0x0a84ff)))
            .on_press(move |this: &mut Files, _, _| this.selected = i)
            .on_click(move |this: &mut Files, e, _| {
                if e.clicks == 2 {
                    this.opened = Some(i);
                }
            })
            .child(text(name).size(13).w(width))
            .child(text(format!("{width:.0} pt")).size(11).color(rgb(0x98989d)))
    }
}

impl View for Files {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let copying = cx.mods().alt;
        col()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .key("files")
            .on_press(|_: &mut Files, _, cx| cx.focus("files"))
            .on_key("escape", |this: &mut Files, _, _| this.typed.clear())
            .on_any_key(|this: &mut Files, e, _| {
                if e.text.is_empty() || e.mods.cmd || e.mods.ctrl {
                    return;
                }
                this.typed.push_str(&e.text.to_lowercase());
                if let Some(i) = NAMES.iter().position(|n| n.to_lowercase().starts_with(&this.typed)) {
                    this.selected = i;
                }
            })
            .child(list(NAMES.len()).key("rows").item_height(24).grow().item(|this: &Files, i| this.row(i)))
            .child(
                row()
                    .h(28)
                    .px(8)
                    .items_center()
                    .child(text(if copying { "Drop to copy" } else { "Drop to move" }).size(11).color(rgb(0x98989d)))
                    .child(spacer())
                    .child(self.opened.map(|i| text(NAMES[i]).size(11).color(rgb(0x98989d)))),
            )
    }
}

coffee::app!(|cx| {
    let files = cx.new(Files { selected: 0, opened: None, typed: String::new() });
    cx.window(Window::new("Files").size(420, 240), files);
});
```

## 15. Dragging between targets, spring-loading, and bands that scroll as one

What's being dragged lives in the view. `on_drag` is the source, drawing a ghost at the
pointer that's `.passthrough()`, so the targets beneath it still take the hit. `on_drag_over` and `on_drop` are the targets:
the same two handlers also hear files dragged in from other apps, with their paths in `e.paths`.
A target that opens after a hold asks for frames from render while the drag rests on it, when no
events arrive. Esc ends the drag with `cx.cancel_drag()`. The two `scroll_x` rows share a key, so a
swipe over either moves both with no re-render, and `on_scroll` keeps a label in step in the same
frame.

```rust
use coffee::*;
use std::time::Instant;

const SPRING: f32 = 0.5;

#[derive(Default)]
struct Board {
    carrying: Option<&'static str>,
    pointer: Option<Point>,
    over: Option<usize>,
    since: Option<Instant>,
    opened: Option<usize>,
    landed: Vec<String>,
    at: f32,
}

impl Board {
    fn folder(&self, i: usize) -> Node {
        let lit = self.over == Some(i);
        col()
            .key(format!("folder{i}"))
            .w(100)
            .h(70)
            .p(6)
            .bg(if lit { rgb(0x0a84ff) } else { rgb(0x2c2c2e) })
            .on_drag_over(move |this: &mut Board, e, _| match e.phase {
                Phase::Began => (this.over, this.since) = (Some(i), Some(Instant::now())),
                Phase::Ended if this.over == Some(i) => (this.over, this.since) = (None, None),
                _ => {}
            })
            .on_drop(move |this: &mut Board, e, _| {
                // Files from another app arrive with paths; an on_drag here has what it's carrying.
                let what = e.paths.first().map(|p| p.display().to_string()).or(this.carrying.map(String::from));
                this.landed.push(format!("{} in folder {i}", what.unwrap_or_default()));
            })
            .child(text(format!("Folder {i}")).size(11))
    }

    fn band(&self, h: f32) -> Node {
        row()
            .key("band")
            .scroll_x()
            .h(h)
            .on_scroll(|this: &mut Board, _, cx| this.at = cx.scroll("band").offset.x)
            .children((0..30).map(|i| col().w(80).border_r(1, rgb(0x3a3a3c)).child(text(i).size(11))))
    }
}

impl View for Board {
    fn render(&mut self, cx: &mut Cx) -> Node {
        // Nothing arrives while a drag rests on a folder, so ask for frames until it opens.
        if let (Some(i), Some(since)) = (self.over, self.since) {
            if since.elapsed().as_secs_f32() >= SPRING {
                (self.opened, self.since) = (Some(i), None);
            } else {
                cx.next_frame(&cx.entity::<Board>());
            }
        }
        stack()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .key("root")
            .on_key("escape", |this: &mut Board, _, cx| {
                if cx.cancel_drag() {
                    (this.carrying, this.pointer) = (None, None);
                }
            })
            .child(
                col()
                    .size_full()
                    .p(12)
                    .gap(10)
                    .child(
                        row()
                            .w(120)
                            .h(30)
                            .bg(rgb(0x3a3a3c))
                            .cursor(Cursor::Grab)
                            .on_drag(|this: &mut Board, e, _| match e.phase {
                                Phase::Began => this.carrying = Some("Report.pdf"),
                                Phase::Changed => this.pointer = Some(e.window_pos),
                                Phase::Ended => (this.carrying, this.pointer) = (None, None),
                                _ => {}
                            })
                            .child(text("Report.pdf").size(11)),
                    )
                    .child(row().gap(10).child(self.folder(0)).child(self.folder(1)))
                    .child(self.band(24.0))
                    .child(text(format!("scrolled {:.0}", self.at)).size(11))
                    .child(self.band(60.0))
                    .child(text(format!("opened {:?}", self.opened)).size(11))
                    .children(self.landed.iter().map(|l| text(l).size(11))),
            )
            .child(self.pointer.map(|p| {
                row().absolute().left(p.x - 30.0).top(p.y - 10.0).p(4).bg(rgba(0x3a3a3cb0)).passthrough().child(text("Report.pdf").size(11))
            }))
    }
}

coffee::app!(|cx| {
    let board = cx.new(Board::default());
    cx.window(Window::new("Board").size(460, 400), board);
});
```

## 16. Real AppKit controls in a list

This hosts an NSButton per row, made once per row and placed by layout. The row's key carries
the data's identity, so a recycled row can't show another row's control, and the action reports
through `native::send`. `coffee::sys::objc` keeps this recipe free of dependencies; the `objc2`
crate works as well.

```rust
use coffee::sys::objc::{send, Class, ClassBuilder, Id, Sel};
use coffee::sys::nsstring;
use coffee::*;
use std::ffi::c_void;

#[derive(Default)]
struct Rows {
    clicks: u32,
}

/// The target every button reports to.
fn target() -> Id {
    thread_local! {
        static TARGET: Id = {
            extern "C" fn clicked(_: Id, _: Sel, sender: Id) {
                native::send(sender, 1.0, "");
            }
            let class: Class = ClassBuilder::new(c"RowsTarget", coffee::class!("NSObject"))
                .method(coffee::sel!("clicked:"), clicked as *const c_void, c"v@:@")
                .register();
            class.alloc_init()
        };
    }
    TARGET.with(|t| *t)
}

fn make_button(title: &str) -> *mut c_void {
    // SAFETY: class and instance messages with the types AppKit documents, on the main thread.
    unsafe {
        let button = coffee::class!("NSButton").alloc_init();
        let _: () = send(button, coffee::sel!("setTitle:"), (nsstring(title),));
        let _: () = send(button, coffee::sel!("setBezelStyle:"), (1usize,));
        let _: () = send(button, coffee::sel!("setTarget:"), (target(),));
        let _: () = send(button, coffee::sel!("setAction:"), (coffee::sel!("clicked:"),));
        button
    }
}

impl View for Rows {
    fn render(&mut self, _: &mut Cx) -> Node {
        col().size_full().bg(rgb(0x1e1e21)).child(text(format!("{} clicks", self.clicks)).key("count").p(8)).child(
            list(1000).key("rows").grow().item_height(32).item(|_: &Rows, i| {
                let button = native::keyed(format!("button-{i}"), || make_button(&format!("Row {i}")));
                row()
                    .items_center()
                    .px(12)
                    .child(unsafe { native::view(button) }.w(120).h(24).on_change(|this: &mut Rows, _, _| this.clicks += 1))
            }),
        )
    }
}

coffee::app!(|cx: &mut Cx| {
    let root = cx.new(Rows::default());
    cx.window(Window::new("Rows").size(360, 480), root);
});
```

## 17. Hold a key for a temporary tool

Design tools pan while space is held and go back to the tool you had when it comes up. `on_key`
fires on the press and again on every auto-repeat (`e.repeat` is true for those), and `on_key_up`
fires when the key comes up, including when the window stops being key with the key still down, so
the tool can't stay on. Both sit on the root, which gets the keys while nothing is focused. Check it
with `coffee key --down space`, `coffee key --repeat space`, `coffee key --up space`.

```rust
use coffee::*;

struct Board {
    offset: Point,
    panning: bool,
    last: Option<Point>,
}

impl View for Board {
    fn render(&mut self, _: &mut Cx) -> Node {
        let offset = self.offset;
        stack()
            .key("board")
            .size_full()
            .bg(rgb(0x1b1b1f))
            .cursor(if self.panning { Cursor::Grab } else { Cursor::Arrow })
            .on_key("space", |this: &mut Board, e, _| {
                if !e.repeat {
                    this.panning = true;
                }
            })
            .on_key_up("space", |this: &mut Board, _, _| {
                this.panning = false;
                this.last = None;
            })
            .on_drag(|this: &mut Board, e, _| {
                if !this.panning {
                    return;
                }
                if let (Phase::Changed, Some(last)) = (e.phase, this.last) {
                    this.offset = pt(this.offset.x + e.pos.x - last.x, this.offset.y + e.pos.y - last.y);
                }
                this.last = (e.phase != Phase::Ended).then_some(e.pos);
            })
            .child(canvas(move |c, bounds| {
                for i in 0..6 {
                    let at = Rect::new(bounds.x + offset.x + 40.0 + 90.0 * i as f32, bounds.y + offset.y + 60.0, 70.0, 70.0);
                    c.rounded(at, 8.0, rgb(0x3b82f6));
                }
            }).size_full())
    }
}

coffee::app!(|cx: &mut Cx| {
    let board = cx.new(Board { offset: pt(0.0, 0.0), panning: false, last: None });
    cx.window(Window::new("Board").size(720, 360), board);
});
```

## 18. Rename in place: commit on Enter or when focus leaves

A layer list where a double-click turns a name into a field. `on_change` runs on every keystroke
and keeps the live text; `on_commit` runs once, when the user presses Enter (the key goes no
further) or clicks away after editing, and that is where the rename ends. The field is a new node,
so `cx.focus("rename")` in the click handler reaches it when the next render adds it, and
`on_focus`/`on_blur` follow it in and out. Check it with `coffee click`, `coffee type`,
`coffee key enter` and `coffee tree`, which shows `selection` and `caret` colors set on a node.

```rust
use coffee::*;

struct Layers {
    names: Vec<String>,
    renaming: Option<usize>,
    note: String,
}

impl View for Layers {
    fn render(&mut self, _: &mut Cx) -> Node {
        col().size_full().bg(rgb(0x1e1e21)).p(12).gap(4)
            .children((0..self.names.len()).map(|i| {
                if self.renaming == Some(i) {
                    input(&self.names[i])
                        .key("rename")
                        .h(24)
                        .px(6)
                        .bg(rgb(0x2a2a30))
                        .selection_color(rgb(0x7c3aed))
                        .caret_color(rgb(0xc4b5fd))
                        .on_change(move |this: &mut Layers, e, _| this.names[i] = e.text.to_string())
                        .on_commit(move |this: &mut Layers, e, _| {
                            this.note = format!("renamed layer {i} to {}", e.text);
                            this.renaming = None;
                        })
                        .on_focus(|this: &mut Layers, _, _| this.note = "renaming".into())
                } else {
                    text(&self.names[i]).h(24).on_click(move |this: &mut Layers, e, cx| {
                        if e.clicks == 2 {
                            this.renaming = Some(i);
                            cx.focus("rename");
                        }
                    })
                }
            }))
            .child(text(&self.note).key("note").size(11).color(rgb(0x9a9aa0)))
    }
}

coffee::app!(|cx: &mut Cx| {
    let layers = cx.new(Layers { names: vec!["Header".into(), "Hero image".into(), "Footer".into()], renaming: None, note: String::new() });
    cx.window(Window::new("Layers").size(320, 240), layers);
});
```

## 19. A document with unsaved changes

A window shows its file's icon and, while it has unsaved changes, the dot in its close button:
`cx.set_document(id, Some(&path), edited)` after every edit and save. `on_should_close` is asked when
the red button or Cmd-W would close the window, and `false` keeps it; the handler asks with
`cx.alert`, a sheet that calls back with the button pressed, and closes the window itself with
`cx.close_window(id)`, which doesn't ask again. `on_should_quit` does the same for Cmd-Q: it answers
`Quit::Later` while the sheet is up and `cx.reply_to_quit(true or false)` once the user has chosen.
Drive it with `coffee click`, `coffee close`, `coffee quit` and `coffee windows`, which lists the file
and `edited`. A sheet needs the window on screen.

```rust
use coffee::*;
use std::path::PathBuf;

struct Note {
    path: PathBuf,
    text: String,
    dirty: bool,
}

impl Note {
    /// Tells the title bar what the document is now.
    fn mark(&self, cx: &mut Cx) {
        cx.set_document(cx.this_window(), Some(&self.path), self.dirty);
    }

    fn save(&mut self, cx: &mut Cx) {
        let _ = std::fs::write(&self.path, &self.text);
        self.dirty = false;
        self.mark(cx);
    }

    /// "Save changes?" as a sheet; `then` runs unless the user cancels, after saving if they asked to.
    fn ask(&self, cx: &mut Cx, then: impl FnOnce(&mut Cx, bool) + 'static) {
        let alert = Alert::new("Save changes?").message("Your changes will be lost if you don't save.").button("Save").button("Cancel").button("Don't Save");
        cx.alert(alert, &cx.entity(), |this: &mut Note, e, cx| match e.button {
            0 => {
                this.save(cx);
                then(cx, true)
            }
            2 => then(cx, true),
            _ => then(cx, false),
        });
    }
}

impl View for Note {
    fn render(&mut self, _: &mut Cx) -> Node {
        col().size_full().bg(rgb(0x1e1e21)).p(12).gap(8)
            .child(editor(&self.text).key("text").grow().on_change(|this: &mut Note, e, cx| {
                this.text = e.text.to_string();
                this.dirty = true;
                this.mark(cx);
            }))
            .child(button(text("Save")).key("save").on_click(|this: &mut Note, _, cx| this.save(cx)))
    }
}

coffee::app!(|cx: &mut Cx| {
    let note = cx.new(Note { path: PathBuf::from("/tmp/note.txt"), text: String::new(), dirty: false });
    let id = cx.window(Window::new("note.txt").size(480, 320), note);
    cx.set_document(id, Some(&PathBuf::from("/tmp/note.txt")), false);
    // The red button: a clean document closes; a dirty one keeps the window and asks.
    cx.on_should_close(id, &note, move |this: &mut Note, cx| {
        if !this.dirty {
            return true;
        }
        this.ask(cx, move |cx, go| if go { cx.close_window(id) });
        false
    });
    // Cmd-Q: the same question, held as "later" until the sheet is answered.
    cx.on_should_quit(&note, |this: &mut Note, cx| {
        if !this.dirty {
            return Quit::Yes;
        }
        this.ask(cx, |cx, go| cx.reply_to_quit(go));
        Quit::Later
    });
});
```

## 20. Copy and paste your own format

Copy puts a selection on the pasteboard as the app's own bytes, as text and as an image, all at once; Paste
takes the richest one it understands, its own bytes first. The app's format has a type name of its own
(`com.example.shapes`). Run this against a private pasteboard while developing, so the clipboard is left
alone: change `pasteboard::general()` to `pasteboard::named("com.example.shapes.test")`, and
`coffee pasteboard com.example.shapes.test` lists what Copy put there.

```rust
use coffee::pasteboard::{self, Item};
use coffee::*;

const SHAPES: &str = "com.example.shapes";

struct Canvas {
    shapes: Vec<u8>,
    status: String,
}

impl View for Canvas {
    fn render(&mut self, _: &mut Cx) -> Node {
        col().size_full().bg(rgb(0x1e1e21)).p(16).gap(8)
            .on_key("cmd-c", |this: &mut Canvas, _, _| {
                let text = format!("{} shapes", this.shapes.len());
                pasteboard::general().set(&[Item::Text(&text), Item::Data(SHAPES, &this.shapes)]);
                this.status = format!("copied {text}");
            })
            .on_key("cmd-v", |this: &mut Canvas, _, _| {
                let board = pasteboard::general();
                this.status = match (board.data(SHAPES), board.text()) {
                    (Some(bytes), _) => {
                        this.shapes.extend(bytes);
                        "pasted shapes".to_string()
                    }
                    (None, Some(text)) => format!("pasted text {text:?}"),
                    (None, None) => "nothing to paste".to_string(),
                };
            })
            .child(text(&self.status).key("status"))
    }
}

coffee::app!(|cx: &mut Cx| {
    let canvas = cx.new(Canvas { shapes: vec![1, 2, 3], status: String::new() });
    cx.window(Window::new("Shapes").size(360, 200), canvas);
});
```

## 21. Vector drawing: curves, dashes and a fill with a hole

A `Path` holds lines, curves and arcs. `fill` paints its inside, `stroke_with` its outline. Both
are anti-aliased by the area they cover.

```rust
use coffee::*;

struct Drawing;

impl View for Drawing {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col().size_full().bg(rgb(0x1c1c1e)).child(
            canvas(|c, b| {
                // A curve with its two handles: a solid 1.5 pt line, and dashed handle lines.
                let (a, c1, c2, d) = (pt(b.x + 40.0, b.y + 200.0), pt(b.x + 80.0, b.y + 40.0), pt(b.x + 240.0, b.y + 260.0), pt(b.x + 300.0, b.y + 80.0));
                let mut curve = Path::new();
                curve.move_to(a).cubic_to(c1, c2, d);
                c.stroke_with(&curve, &Stroke::new(1.5).cap(Cap::Round), rgb(0x0a84ff));
                let mut handles = Path::new();
                handles.move_to(a).line_to(c1).move_to(d).line_to(c2);
                c.stroke_with(&handles, &Stroke::new(1).dash(&[4.0, 3.0], 0.0), rgb(0x8e8e93));
                for p in [a, c1, c2, d] {
                    c.circle(p, 3.0, rgb(0xffffff));
                }
                // A ring: two circles filled even-odd, so the inner one is a hole whichever way it goes.
                let mut ring = Path::new();
                ring.arc(pt(b.x + 440.0, b.y + 140.0), 70.0, 0.0, std::f32::consts::TAU).close();
                ring.arc(pt(b.x + 440.0, b.y + 140.0), 40.0, 0.0, std::f32::consts::TAU).close();
                c.fill_even_odd(&ring, rgb(0xff9f0a));
                // A triangle outline with round joins.
                let mut tri = Path::new();
                tri.move_to(pt(b.x + 60.0, b.y + 330.0)).line_to(pt(b.x + 200.0, b.y + 300.0)).line_to(pt(b.x + 120.0, b.y + 380.0)).close();
                c.stroke_with(&tri, &Stroke::new(6).join(Join::Round), rgb(0x30d158));
            })
            .grow(),
        )
    }
}

coffee::app!(|cx| {
    let app = cx.new(Drawing);
    cx.window(Window::new("Drawing").size(620, 460), app);
});
```

## 22. Icons and tiles: a tinted PDF, and parts of a picture in a canvas

A PDF is drawn at the size it's shown, so one file serves every size. `.tint(color)` draws its alpha in
a colour, which is how a template icon follows light and dark. In a `canvas`, `c.image(&pixels, src, dst)`
draws part of a `Pixels` (`src` in its own pixels) scaled into `dst` (points), which is how a big picture is
shown as tiles. On macOS and iOS, `cx.set_image_cache_budget(64 << 20)` in setup gives Coffee a
64 MiB target for decoded pictures like the PDF. It doesn't limit the `Pixels` you own.

```rust
use coffee::*;

// Any one-page PDF; `include_bytes!("icon.pdf")` works the same, and a `&str` path is read from disk.
static ICON: &str = "icons/search.pdf";

struct Page {
    picture: Pixels,
}

impl View for Page {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let ink = if cx.is_dark() { rgb(0xf2f2f7) } else { rgb(0x1c1c1e) };
        let picture = self.picture.clone();
        col()
            .size_full()
            .p(20)
            .gap(16)
            .child(row().gap(12).children([16, 24, 48].map(|size| image(ICON).w(size).h(size).tint(ink))))
            .child(
                canvas(move |c, b| {
                    // The picture's left half, then its right half, each scaled up 2x.
                    let half = Rect::new(0.0, 0.0, 128.0, 256.0);
                    c.image(&picture, half, Rect::new(b.x, b.y, 128.0, 256.0));
                    c.image_alpha(&picture, Rect::new(128.0, 0.0, 128.0, 256.0), Rect::new(b.x + 140.0, b.y, 128.0, 256.0), 0.6);
                })
                .h(260),
            )
    }
}

coffee::app!(|cx| {
    let pixels: Vec<u8> = (0..256 * 256).flat_map(|i| [(i % 256) as u8, (i / 256) as u8, 128, 255]).collect();
    let app = cx.new(Page { picture: Pixels::new(256, 256, 2.0, pixels) });
    cx.window(Window::new("Icons and tiles").size(340, 380), app);
});
```

## 23. A colour picker's fields: stacked gradients

A saturation/brightness field is two gradients stacked, a hue slider is one with a stop every 60°.
`bg_gradient` fills a node's box, so each is a plain node.

```rust
use coffee::*;

struct Picker {
    hue: f32,
}

/// The fully saturated colour at `hue` degrees.
fn hue_color(hue: f32) -> Color {
    let h = hue.rem_euclid(360.0) / 60.0;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    let (r, g, b) = match h as u32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    Color { r, g, b, a: 1.0 }
}

impl View for Picker {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let rainbow: Vec<(f32, Color)> = (0..=6).map(|i| (i as f32 / 6.0, hue_color(i as f32 * 60.0))).collect();
        col()
            .size_full()
            .p(20)
            .gap(12)
            .bg(rgb(0x2c2c2e))
            .child(
                // White at the left to the hue at the right, then clear at the top to black at the bottom over it.
                stack()
                    .w(240)
                    .h(160)
                    .rounded(6)
                    .clip()
                    .bg_gradient(Gradient::linear(90.0, &[(0.0, Color::WHITE), (1.0, hue_color(self.hue))]))
                    .child(col().size_full().bg_gradient(Gradient::linear(180.0, &[(0.0, Color::BLACK.alpha(0.0)), (1.0, Color::BLACK)]))),
            )
            .child(
                row().w(240).h(14).rounded(7).bg_gradient(Gradient::linear(90.0, &rainbow))
                    .on_click(|this: &mut Picker, e, _| this.hue = (e.pos.x / 240.0 * 360.0).clamp(0.0, 359.0)),
            )
    }
}

coffee::app!(|cx| {
    let app = cx.new(Picker { hue: 200.0 });
    cx.window(Window::new("Picker").size(280, 260), app);
});
```

## 24. A tool menu: titles that follow state, icons, ⌥ variants, and a pop-up button

One function serves a table of rows through `.id(..)`, which the handler reads as `e.text`. Titles,
visibility and checks are read from your state as each menu opens, so the menus are built once. The
zoom button pops a menu over itself with the current zoom on it, as an `NSPopUpButton` does; try it
from a terminal with `coffee click`, then `coffee menu`, then `coffee menu 2`.

```rust
use coffee::*;

const TOOLS: [(&str, &str, &str, &str); 3] =
    [("rectangle", "Rectangle", "r", "rectangle"), ("oval", "Oval", "o", "circle"), ("text", "Text", "t", "textformat")];
const ZOOMS: [&str; 4] = ["50%", "100%", "200%", "Fit"];

struct Editor {
    tool: &'static str,
    moves: usize,
    rulers: bool,
    zoom: usize,
}

impl Editor {
    fn pick(&mut self, e: &Event, _: &mut Cx) {
        if let Some((id, ..)) = TOOLS.iter().find(|t| t.0 == e.text) {
            self.tool = id;
        }
    }
}

impl View for Editor {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .p(16)
            .gap(12)
            .child(text(format!("tool: {}   zoom: {}", self.tool, ZOOMS[self.zoom])))
            .child(
                button(text(format!("{} ▾", ZOOMS[self.zoom])))
                    .key("zoom")
                    .w(90)
                    .h(24)
                    .px(8)
                    .rounded(5)
                    .bg(rgb(0x2a2a2d))
                    .on_click(|this: &mut Editor, _, cx| {
                        let me = cx.entity::<Editor>();
                        let mut menu = Menu::new("");
                        for (i, zoom) in ZOOMS.iter().enumerate() {
                            menu = menu
                                .item(zoom, "", &me, move |this: &mut Editor, _, _| this.zoom = i)
                                .checked(&me, move |this: &Editor| this.zoom == i);
                        }
                        if let Some(anchor) = cx.anchor("zoom") {
                            cx.pop_up_menu(menu, anchor, Some(this.zoom));
                        }
                    }),
            )
    }
}

fn menus(me: &Entity<Editor>, _cx: &mut Cx) -> Vec<Menu> {
    let mut tools = Menu::new("Tools");
    for (id, title, key, icon) in TOOLS {
        // Bare keys are shortcuts, and a letter typed into a text field never reaches them.
        tools = tools.item(title, key, me, |this: &mut Editor, e, cx| this.pick(e, cx)).id(id).icon(icon);
    }
    vec![
        Menu::app(),
        Menu::new("Edit")
            .item("Undo", "cmd-z", me, |this: &mut Editor, _, _| this.moves -= 1)
            .title(me, |this: &Editor| if this.moves > 0 { format!("Undo Move {}", this.moves) } else { "Undo".into() })
            .enabled(me, |this: &Editor| this.moves > 0)
            .item("Move", "m", me, |this: &mut Editor, _, _| this.moves += 1),
        Menu::new("View")
            .item("Show Rulers", "ctrl-cmd-r", me, |this: &mut Editor, _, _| this.rulers ^= true)
            .title(me, |this: &Editor| if this.rulers { "Hide Rulers".into() } else { "Show Rulers".into() })
            .section_header("Zoom")
            .item("Zoom In", "cmd-=", me, |this: &mut Editor, _, _| this.zoom = (this.zoom + 1).min(ZOOMS.len() - 1))
            .indent(1)
            .item("Zoom Out", "cmd--", me, |this: &mut Editor, _, _| this.zoom = this.zoom.saturating_sub(1))
            .indent(1)
            .item("Zoom to Fit", "f5", me, |this: &mut Editor, _, _| this.zoom = ZOOMS.len() - 1)
            .indent(1)
            .enter_full_screen(),
        tools
            .separator()
            .item("Close", "cmd-w", me, |_: &mut Editor, _, cx| cx.close_window(cx.this_window()))
            .item("Close All", "alt-cmd-w", me, |_: &mut Editor, _, cx| {
                for w in cx.windows() {
                    cx.close_window(w);
                }
            })
            .alternate(),
        Menu::window(),
    ]
}

coffee::app!(|cx: &mut Cx| {
    let me = cx.new(Editor { tool: "rectangle", moves: 0, rulers: false, zoom: 1 });
    cx.menus_from(&me, menus);
    cx.window(Window::new("Editor").size(420, 240), me);
});
```

## 25. Custom controls VoiceOver understands

A checkbox, a radio pair, a slider and an outline drawn with nodes. Each says its role, an identifier tests find
it by, and its value; outline rows add a level and a selection, and the slider an `.on_adjust`, which
VoiceOver calls to raise or lower it. `coffee a11y --local` prints the
nested tree these make, and `coffee a11y press snap` presses the checkbox as VoiceOver does.
On Mac, for rows selected by a drag instead of a click, use `.on_ax_select(..)` beside `.ax_selected(..)` to handle selection directly.
Add `.on_ax_action("Open", move |this: &mut Panel, _, _| this.layer = i)` for a separate named action.

```rust
use coffee::*;

const LAYERS: [(&str, usize); 4] = [("Page 1", 0), ("Header", 1), ("Logo", 2), ("Footer", 1)];

struct Panel {
    snap: bool,
    unit: usize,
    opacity: f32,
    layer: usize,
}

impl View for Panel {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let radio = |i: usize, name: &'static str| {
            row()
                .key(format!("unit-{i}"))
                .child(text(name))
                .ax(Role::Radio)
                .ax_id(format!("unit.{name}"))
                .ax_value(usize::from(self.unit == i))
                .on_click(move |this: &mut Panel, _, _| this.unit = i)
        };
        col()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .p(16)
            .gap(10)
            .child(
                row()
                    .key("snap")
                    .gap(6)
                    .child(symbol(if self.snap { "checkmark.square" } else { "square" }))
                    .child(text("Snap to grid"))
                    // The text inside is its label; a press runs the click.
                    .ax(Role::Checkbox)
                    .ax_id("snap")
                    .ax_value(usize::from(self.snap))
                    .on_click(|this: &mut Panel, _, _| this.snap ^= true),
            )
            .child(row().gap(8).ax(Role::Group).ax_id("units").child(radio(0, "px")).child(radio(1, "pt")))
            .child(
                row()
                    .key("opacity")
                    .w(120)
                    .h(14)
                    .bg(rgb(0x3a3a3c))
                    .child(row().h_full().w(120.0 * self.opacity).bg(rgb(0x0a84ff)))
                    .ax(Role::Slider)
                    .ax_id("opacity")
                    .ax_value(self.opacity)
                    .label("Opacity")
                    .on_drag(|this: &mut Panel, e, _| this.opacity = (e.pos.x / 120.0).clamp(0.0, 1.0))
                    // One step up (1.0) or down (-1.0) from VoiceOver.
                    .on_adjust(|this: &mut Panel, e, _| this.opacity = (this.opacity + e.value * 0.1).clamp(0.0, 1.0)),
            )
            .child(
                col()
                    .ax(Role::Outline)
                    .ax_id("layers")
                    .label("Layers")
                    .children(LAYERS.iter().enumerate().map(|(i, (name, level))| {
                        row()
                            .key(format!("layer-{i}"))
                            .pl(12.0 * *level as f32)
                            .child(text(*name))
                            .ax(Role::Row)
                            .ax_subrole("AXOutlineRow")
                            .ax_id(format!("layer.{i}"))
                            .ax_level(*level)
                            .ax_selected(self.layer == i)
                            .on_click(move |this: &mut Panel, _, _| this.layer = i)
                    })),
            )
    }
}

coffee::app!(|cx: &mut Cx| {
    let panel = cx.new(Panel { snap: false, unit: 0, opacity: 0.5, layer: 0 });
    cx.window(Window::new("Panel").size(320, 260), panel);
});
```

## 26. A popover with a field and a Done button

The button's `cx.anchor("tag")` is where it's painted, scroll applied. The popover's view is its own
entity: it holds the app's entity to change, and its `PopoverId` so Escape and Done can close it, and
the app hears about the close through `on_popover_closed`. Its root is `.self_start()`, so the popover is
as tall as its rows.

```rust
use coffee::*;

struct Tags {
    open: bool,
    tags: Vec<String>,
}

impl View for Tags {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .p(16)
            .gap(8)
            .child(text(format!("tags: {}", self.tags.join(", "))))
            .child(
                button(text("Add tag ▾"))
                    .key("tag")
                    .w(100)
                    .h(26)
                    .on_click(|this: &mut Tags, _, cx| {
                        let Some(anchor) = cx.anchor("tag") else { return };
                        let picker = cx.new(Picker { id: None, tags: cx.entity::<Tags>(), name: String::new(), recent: this.tags.clone() });
                        let id = cx.popover(Popover::new(anchor, Edge::Bottom).behavior(PopoverBehavior::Transient), picker);
                        picker.update(cx, |p, _| p.id = Some(id));
                        this.open = true;
                        cx.on_popover_closed(id, &cx.entity::<Tags>(), |this: &mut Tags, _| this.open = false);
                    }),
            )
    }
}

/// The view in the popover. Closing the popover releases it, so what it edits lives in `tags`.
struct Picker {
    id: Option<PopoverId>,
    tags: Entity<Tags>,
    name: String,
    recent: Vec<String>,
}

impl Picker {
    fn done(&mut self, cx: &mut Cx) {
        let name = std::mem::take(&mut self.name);
        if !name.is_empty() {
            self.tags.update(cx, |t, _| t.tags.push(name));
        }
        if let Some(id) = self.id {
            cx.close_popover(id);
        }
    }
}

impl View for Picker {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col()
            .self_start()
            .w(220)
            .p(12)
            .gap(8)
            .on_key("escape", |this: &mut Picker, _, cx| this.done(cx))
            .child(input(&self.name).key("name").placeholder("Tag").on_change(|this: &mut Picker, e, _| this.name = e.text.to_string()))
            .children(self.recent.iter().map(|t| text(t)))
            .child(button(text("Done")).key("done").on_click(|this: &mut Picker, _, cx| this.done(cx)))
    }
}

coffee::app!(|cx: &mut Cx| {
    let tags = cx.new(Tags { open: false, tags: vec!["red".into(), "blue".into()] });
    cx.window(Window::new("Tags").size(420, 240), tags);
});
```

## 27. A test that drives the app in process

`tests/ui.rs` with `[[test]] name = "ui" harness = false` in `Cargo.toml`, run by `cargo test`. The
window opens hidden and nothing takes focus. Each driver call finishes its frames before it returns, so
the assertion on the next line sees the result. Put the app's own types in `src/lib.rs` to share them with
`main.rs`; they're in this file here to keep it whole.

```rust
use coffee::*;

#[derive(Default)]
struct Counter {
    count: u32,
    name: String,
    zoom: f32,
}

impl View for Counter {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        stack()
            .size_full()
            .child(text(format!("count {} name {:?} zoom {:.2}", self.count, self.name, self.zoom)).absolute().left(10).top(10))
            .child(button(text("add")).key("add").absolute().left(10).top(40).w(60).h(30).on_click(|this: &mut Counter, _, _| this.count += 1))
            .child(input(&self.name).key("name").absolute().left(10).top(80).w(200).on_change(|this: &mut Counter, e, _| this.name = e.text.to_string()))
            .child(col().key("canvas").absolute().left(10).top(120).w(200).h(100).on_pinch(|this: &mut Counter, e, _| this.zoom *= 1.0 + e.value))
    }
}

fn main() {
    run_test(
        |cx| {
            let counter = cx.new(Counter { zoom: 1.0, ..Counter::default() });
            cx.window(Window::new("counter").size(400, 300), counter);
        },
        |cx| {
            let mut d = cx.driver(cx.windows()[0]);
            d.click(30.0, 55.0);
            assert!(d.tree(None).contains("count 1"), "a click ran on_click");
            // keys go where a keyboard would send them: the window `activate_window` made key (nothing comes on screen in a test)
            let window = d.window();
            d.cx().activate_window(window);
            d.keyboard().key("escape");
            d.type_into("name", "Ada");
            assert!(d.tree(None).contains("Ada"), "typing reached the field");
            d.pinch(Point { x: 100.0, y: 170.0 }, 2.0);
            assert!(d.tree(None).contains("zoom 2.00"));
            // Frame cost with a pinch each frame, on a window that isn't on screen.
            assert!(d.perf(60, Drive::Pinch("canvas")).starts_with("60 frames"));
        },
    )
}
```

## 28. A phone screen: safe areas, a system tab bar and haptics

`cx.safe_area()` is what the status bar, the Dynamic Island and the home indicator cover. It is zero on a
Mac, so one render serves both. `native::tab_bar` is the system's own tab bar: a `UITabBar` on a phone and a
segmented control on a Mac. Give it the full width and the bottom edge of the window, with no padding: the
system insets it. Its `.on_change` says which tab was chosen. The root pads its top by `safe.top` and its
content by the bar's own height, so the last row scrolls clear of it. `cx.haptic(..)` is the tap a finger
gets for a change, and does nothing on a Mac.

```rust
use coffee::*;

const BG: Color = rgb(0x101014);
const CARD: Color = rgb(0x1c1c22);
const DIM: Color = rgb(0x8e8e93);
const ACCENT: Color = rgb(0x0a84ff);
const TABS: [(&str, &str); 3] = [("Home", "house"), ("Browse", "square.grid.2x2"), ("You", "person")];

/// The system tab bar's height on this screen: 49 points plus the home indicator on a phone, a flat
/// 64 on a tablet, and a shorter segmented control on a Mac.
fn tab_h(cx: &mut Cx) -> f32 {
    if cfg!(target_os = "ios") {
        if cx.window_size().w >= 700.0 { 64.0 } else { 49.0 + cx.safe_area().bottom.max(34.0) }
    } else {
        36.0
    }
}

struct Brew {
    tab: usize,
    saved: Vec<bool>,
}

impl Brew {
    fn tab_bar(&self, cx: &mut Cx) -> Node {
        let width = cx.window_size().w;
        // Where UIKit floats the capsule its item views live in: 21 points in from either edge on a
        // phone, a fixed 367 points centred on a tablet. The `#tab-N` nodes are layout and VoiceOver
        // only: nothing of Coffee's is drawn over the bar, so a finger lands on UIKit's own buttons.
        let (cap_w, cap_h) = if width >= 700.0 { (367.0, 44.0) } else { ((width - 42.0).max(200.0), 62.0) };
        let cap_x = if width >= 700.0 { (width - cap_w) * 0.5 } else { 21.0 };
        let seg = cap_w / TABS.len() as f32;
        let mut bar = stack().key("tab-bar").absolute().left(0).right(0).bottom(0).h(tab_h(cx)).child(
            native::tab_bar(&TABS, self.tab)
                .key("native-tab-bar")
                .size_full()
                .on_change(|this: &mut Brew, e, cx| {
                    let i = e.value as usize;
                    if i < TABS.len() && this.tab != i {
                        this.tab = i;
                        // One tick for one step, the same as a picker's wheel.
                        cx.haptic(Haptic::Selection);
                    }
                }),
        );
        for (i, (name, _)) in TABS.iter().enumerate() {
            bar = bar.child(
                col()
                    .key(format!("tab-{i}"))
                    .ax(Role::Button)
                    .label(*name)
                    .absolute()
                    .left(cap_x + seg * i as f32)
                    .top(0)
                    .w(seg)
                    .h(cap_h)
                    .on_click(move |this: &mut Brew, _, cx| {
                        if this.tab != i {
                            this.tab = i;
                            cx.haptic(Haptic::Selection);
                        }
                    }),
            );
        }
        bar
    }
}

impl View for Brew {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let safe = cx.safe_area();
        col()
            .size_full()
            .bg(BG)
            .pt(safe.top)
            .child(
                row().px(20).pt(8).pb(12).items_center()
                    .child(text("Brews").size(28).bold().color(Color::WHITE))
                    .child(spacer())
                    .child(symbol("bell").size(17).color(DIM)),
            )
            .child(
                list(self.saved.len())
                    .key("brews")
                    .grow()
                    // The list reaches the bottom of the screen, so its rows pass behind the floating
                    // bar; its own bottom padding is what lifts the last row clear of it.
                    .pb(tab_h(cx) + 16.0)
                    .item_height(68.0)
                    .item(|this: &Brew, i| {
                        row()
                            .mx(16)
                            .px(14)
                            .h(56)
                            .rounded(14)
                            .gap(12)
                            .items_center()
                            .bg(CARD)
                            .child(symbol("cup.and.saucer").size(18).color(ACCENT))
                            .child(text(format!("Brew {i}")).size(15).color(Color::WHITE))
                            .child(spacer())
                            .child(symbol(if this.saved[i] { "heart.fill" } else { "heart" }).size(17).color(if this.saved[i] { ACCENT } else { DIM }))
                            .on_click(move |this: &mut Brew, _, cx| {
                                this.saved[i] ^= true;
                                // A tap that changed something gets a light tap; a refusal would be an error.
                                cx.haptic(Haptic::Light);
                            })
                    }),
            )
            .child(self.tab_bar(cx))
    }
}

coffee::app!(|cx: &mut Cx| {
    let app = cx.new(Brew { tab: 0, saved: vec![false; 12] });
    cx.window(Window::new("Brew").size(390, 844), app);
});
```

For a bar of your own over scrolling content, use `native::glass(radius)` with `.above_native()` on what sits on it.

## 29. A keyboard-avoiding form with live native search

`native::search_field` is the system search field (`NSSearchField`, `UISearchTextField`), and its
`.on_change` gets the text as it is typed, so a live filter needs nothing else. `cx.keyboard_inset()` is
how much of the window the software keyboard hides: zero on a Mac, and zero on a phone while it is down.
A form that pads its bottom by it never hides a field behind the keyboard. When a field lower down takes
the keyboard, the button under it has to come back into view, and that is a handler's job:
`cx.anchor("create")` says where the button is painted now, and `cx.scroll_to("form", ..)` moves the form
by just the part of it the keyboard covers.

```rust
use coffee::*;

struct Compose {
    query: String,
    tags: Vec<String>,
    note: String,
}

impl Compose {
    /// The tags the search field lets through.
    fn matches(&self) -> Vec<String> {
        let q = self.query.to_lowercase();
        self.tags.iter().filter(|t| q.is_empty() || t.to_lowercase().contains(&q)).cloned().collect()
    }

    /// Scroll the form by as much as the keyboard covers of the Create button.
    fn keep_create_visible(&mut self, cx: &mut Cx) {
        let kb = cx.keyboard_inset();
        if kb <= 0.0 {
            return;
        }
        let Some(button) = cx.anchor("create") else { return };
        let covered = (button.y + button.h) - (cx.window_size().h - kb);
        if covered > 0.0 {
            let offset = cx.scroll_offset("form");
            cx.scroll_to("form", pt(0.0, offset.y + covered), true);
        }
    }
}

impl View for Compose {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let safe = cx.safe_area();
        let kb = cx.keyboard_inset();
        let tags = self.matches();
        col()
            .size_full()
            .bg(rgb(0x101014))
            .pt(safe.top)
            .child(row().px(20).h(48).items_center().child(text("New brew").size(17).bold().color(Color::WHITE)))
            .child(
                col()
                    .key("form")
                    .scroll_y()
                    .grow()
                    .p(20)
                    .gap(14)
                    // The form ends where the keyboard starts, so nothing in it can be typed over.
                    .pb(kb + 20.0)
                    .child(
                        native::search_field(&self.query)
                            .key("tag-search")
                            .h(38)
                            .grow()
                            .on_change(|this: &mut Compose, e, _| this.query = e.text.to_string()),
                    )
                    .child(
                        col().gap(8).children(tags.iter().map(|tag| {
                            row()
                                .h(44)
                                .px(12)
                                .items_center()
                                .rounded(10)
                                .bg(rgba(0xffffff10))
                                .child(text(tag).size(14).color(Color::WHITE))
                                .child(spacer())
                                .child(symbol("plus.circle").size(16).color(rgb(0x0a84ff)))
                        })),
                    )
                    .child(
                        editor(&self.note)
                            .key("note")
                            .h(160)
                            .placeholder("Tasting notes")
                            .on_change(|this: &mut Compose, e, cx| {
                                this.note = e.text.to_string();
                                // Typing means the keyboard is up: bring the button back into view.
                                this.keep_create_visible(cx);
                            }),
                    )
                    .child(
                        button(text("Create").size(15).color(Color::WHITE))
                            .key("create")
                            .h(46)
                            .rounded(14)
                            .bg(rgb(0x0a84ff))
                            .on_click(|this: &mut Compose, _, cx| {
                                this.note.clear();
                                cx.haptic(Haptic::Success);
                            }),
                    ),
            )
    }
}

coffee::app!(|cx: &mut Cx| {
    let app = cx.new(Compose {
        query: String::new(),
        tags: vec!["Espresso".into(), "Filter".into(), "Cold brew".into(), "Macchiato".into(), "Flat white".into()],
        note: String::new(),
    });
    cx.window(Window::new("Brew").size(390, 844), app);
});
```

Drive it from the terminal with `coffee type --into tag-search cold` and then `coffee tree`: the filter
shows in the tree, and the form's scroll offset moves by the part of the button the keyboard covers. On
an iPhone the same code lays out in the space the keyboard leaves.

## 30. A sheet, a context menu, the share sheet and swipe-back

Three surfaces and one back gesture, written once for both platforms. `cx.popover(..)` is an `NSPopover`
on a Mac and on an iPhone a page sheet with the system's medium and large detents and its grabber;
`cx.context_menu(..)` is a menu at the pointer, and on a phone it opens from a long press;
`cx.share(..)` is the system share sheet; and `.on_key("cmd-[", ..)` hears a Mac's chord, an iPad
keyboard's, and an iPhone's left-edge swipe, which fires the same chord.

```rust
use coffee::*;

struct Article {
    depth: u32,
    posts: usize,
    shares: u32,
    sheet: Option<PopoverId>,
}

impl Article {
    /// ⌘[ and a left-edge swipe: close what is open, else step back a chapter.
    fn back(&mut self, cx: &mut Cx) {
        if let Some(id) = self.sheet.take() {
            cx.close_popover(id);
        } else if self.depth > 0 {
            self.depth -= 1;
        }
        cx.haptic(Haptic::Light);
    }

    fn share(&mut self, cx: &mut Cx) {
        self.shares += 1;
        // Where the button is painted now, for the iPad popover or the Mac picker to point at.
        let anchor = cx.anchor("share");
        cx.share(format!("Chapter {} — from Barista", self.depth + 1), anchor);
        cx.haptic(Haptic::Light);
    }

    fn menu(&mut self, cx: &mut Cx) {
        let menu = Menu::new("")
            .action("Share", |this: &mut Article, _, cx| this.share(cx))
            .action("Copy link", |this: &mut Article, _, cx| {
                this.shares += 1;
                cx.haptic(Haptic::Selection);
            })
            .action("Report", |_: &mut Article, _, cx| cx.haptic(Haptic::Warning));
        cx.context_menu(menu);
        cx.haptic(Haptic::Medium);
    }

    fn open_comments(&mut self, cx: &mut Cx) {
        let Some(anchor) = cx.anchor("comments") else { return };
        let article = cx.entity::<Article>();
        let draft = cx.new(Draft { article, id: None, note: String::new() });
        let id = cx.popover(Popover::new(anchor, Edge::Bottom).size(360.0, 320.0), draft);
        draft.update(cx, |d, _| d.id = Some(id));
        self.sheet = Some(id);
        cx.on_popover_closed(id, &cx.entity::<Article>(), |this: &mut Article, _| this.sheet = None);
        cx.haptic(Haptic::Light);
    }
}

impl View for Article {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let safe = cx.safe_area();
        let title = format!("Chapter {}", self.depth + 1);
        col()
            .size_full()
            .bg(rgb(0x101014))
            .pt(safe.top)
            // One binding: ⌘[ on a Mac, on an iPad's keyboard, and from an iPhone's left edge.
            .on_key("cmd-[", |this: &mut Article, _, cx| this.back(cx))
            .child(
                row().px(16).h(52).items_center().gap(8)
                    .child(
                        button(symbol("chevron.left").size(15).color(rgb(0x0a84ff)))
                            .key("back")
                            .w(36)
                            .h(36)
                            .rounded_full()
                            .on_click(|this: &mut Article, _, cx| this.back(cx)),
                    )
                    .child(text(&title).size(17).bold().color(Color::WHITE).grow())
                    .child(
                        button(symbol("ellipsis.circle").size(17).color(rgb(0x8e8e93)))
                            .key("more")
                            .w(36)
                            .h(36)
                            .rounded_full()
                            .on_right_click(|this: &mut Article, _, cx| this.menu(cx))
                            .on_click(|this: &mut Article, _, cx| this.menu(cx)),
                    )
                    .child(
                        button(symbol("square.and.arrow.up").size(16).color(rgb(0x0a84ff)))
                            .key("share")
                            .w(36)
                            .h(36)
                            .rounded_full()
                            .on_click(|this: &mut Article, _, cx| this.share(cx)),
                    ),
            )
            .child(
                col()
                    .key("body")
                    .scroll_y()
                    .grow()
                    .p(20)
                    .gap(14)
                    .child(text("Swipe in from the left edge, press ⌘[, or tap the chevron.").size(15).color(rgb(0xd0d0d5)).line_height(1.4))
                    .child(text(format!("{} comments, shared {} times", self.posts, self.shares)).size(12).color(rgb(0x8e8e93)))
                    .child(
                        button(text("Comments").size(14).color(Color::WHITE))
                            .key("comments")
                            .h(42)
                            .rounded(12)
                            .bg(rgba(0xffffff14))
                            .on_click(|this: &mut Article, _, cx| this.open_comments(cx)),
                    ),
            )
            .child(
                row().px(16).pb(safe.bottom + 12.0).child(
                    button(text("Share").size(15).color(Color::WHITE))
                        .key("share-bottom")
                        .grow()
                        .h(46)
                        .rounded(14)
                        .bg(rgb(0x0a84ff))
                        .on_click(|this: &mut Article, _, cx| this.share(cx)),
                ),
            )
    }
}

/// What the sheet holds. It edits the app's own entity, so closing the sheet loses nothing.
struct Draft {
    article: Entity<Article>,
    id: Option<PopoverId>,
    note: String,
}

impl Draft {
    fn post(&mut self, cx: &mut Cx) {
        let note = std::mem::take(&mut self.note);
        if !note.is_empty() {
            self.article.update(cx, |a, _| a.posts += 1);
        }
        if let Some(id) = self.id {
            cx.close_popover(id);
        }
    }
}

impl View for Draft {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let posts = self.article.read(cx).posts;
        col()
            .size_full()
            .p(16)
            .gap(10)
            .bg(rgb(0x1c1c22))
            .on_key("escape", |this: &mut Draft, _, cx| this.post(cx))
            .child(
                row().items_center()
                    .child(text("Comments").size(17).bold().color(Color::WHITE))
                    .child(spacer())
                    .child(button(text("Done")).key("done").on_click(|this: &mut Draft, _, cx| this.post(cx))),
            )
            .child(text(format!("{posts} so far")).size(12).color(rgb(0x8e8e93)))
            .child(
                editor(&self.note)
                    .key("note")
                    .grow()
                    .placeholder("Add a comment")
                    .on_change(|this: &mut Draft, e, _| this.note = e.text.to_string()),
            )
            .child(
                button(text("Post").size(14).color(Color::WHITE))
                    .key("post")
                    .h(40)
                    .rounded(12)
                    .bg(rgb(0x0a84ff))
                    .on_click(|this: &mut Draft, _, cx| this.post(cx)),
            )
    }
}

coffee::app!(|cx: &mut Cx| {
    let app = cx.new(Article { depth: 2, posts: 3, shares: 0, sheet: None });
    cx.window(Window::new("Article").size(390, 844), app);
});
```

`coffee key cmd-[` drives the back binding on the Mac and the simulator alike; on a phone a finger
swiping in from the left edge sends the same chord.

## 31. Fetch a URL and download a file

`coffee::http::Request` sends over the system's URL loading system and calls back on the main
thread. Any HTTP status is `Ok`; `Err` means no response arrived. Keep the `Task` it returns:
dropping it cancels the request, so store it in your view (or call `.detach()`).

```rust
use coffee::http::{Request, Task};
use coffee::*;
use std::path::PathBuf;

struct Download {
    status: String,
    progress: f32,
    task: Option<Task>,
    path: PathBuf,
}

impl Download {
    fn start(&mut self, cx: &mut Cx) {
        let _ = std::fs::remove_file(&self.path);
        self.status = "downloading".to_string();
        self.progress = 0.0;
        let me = cx.entity::<Download>();
        let progress_me = me;
        let done_me = me;
        let path = self.path.clone();
        let task = Request::get("https://example.com/file.bin")
            .header("Accept", "application/octet-stream")
            .timeout(std::time::Duration::from_secs(30))
            .download(
                &path,
                cx,
                move |amount, cx| progress_me.update(cx, |this: &mut Download, _| this.progress = amount),
                move |result, cx| {
                    done_me.update(cx, |this: &mut Download, _| {
                        this.task = None;
                        this.status = match result {
                            Ok(response) => format!("done: HTTP {}", response.status),
                            Err(error) => format!("{:?}: {}", error.kind, error.message),
                        };
                    });
                },
            );
        self.task = Some(task);
    }
}

impl View for Download {
    fn render(&mut self, _: &mut Cx) -> Node {
        col().p(16).gap(8)
            .child(text(&self.status).color(Color::WHITE))
            .child(text(format!("{:.0}%", self.progress * 100.0)).color(rgb(0x8e8e93)))
            .child(button(text("Download")).key("download").on_click(|this: &mut Download, _, cx| this.start(cx)))
    }
}

coffee::app!(|cx: &mut Cx| {
    let view = cx.new(Download {
        status: "ready".to_string(),
        progress: 0.0,
        task: None,
        path: std::env::temp_dir().join("coffee-download-recipe.bin"),
    });
    cx.window(Window::new("Download").size(320, 160), view);
});
```

## 32. Store a secret in the Keychain

`coffee::keychain` keeps generic passwords in the user's login keychain under a service and an
account. Values are bytes and are never logged; failures carry the system's OSStatus.

```rust
use coffee::*;

struct Vault {
    token: String,
    status: String,
}

impl View for Vault {
    fn render(&mut self, _: &mut Cx) -> Node {
        col().p(16).gap(8)
            .child(text(&self.status).color(Color::WHITE))
            .child(
                button(text("Save token")).key("save").on_click(|this: &mut Vault, _, _| {
                    this.status = match coffee::keychain::set("com.example.vault", "token", this.token.as_bytes()) {
                        Ok(()) => "saved".to_string(),
                        Err(status) => format!("keychain error {status}"),
                    };
                }),
            )
            .child(
                button(text("Load token")).key("load").on_click(|this: &mut Vault, _, _| {
                    this.status = match coffee::keychain::get("com.example.vault", "token") {
                        Ok(Some(bytes)) => format!("loaded {} bytes", bytes.len()),
                        Ok(None) => "nothing saved".to_string(),
                        Err(status) => format!("keychain error {status}"),
                    };
                }),
            )
    }
}

coffee::app!(|cx: &mut Cx| {
    let view = cx.new(Vault { token: "secret".to_string(), status: "ready".to_string() });
    cx.window(Window::new("Vault").size(320, 160), view);
});
```

## 33. Hot updates: hold while busy and hear a failure

`cx.hold_hot_updates(true)` keeps a loaded, ready hot update waiting until released with `false`, with
no timer and no polling; releasing queues the swap for the next main-queue turn, so the swap never
happens inside the release call. `cx.install_hot_update_or(path, |reason, cx| ..)` is
`cx.install_hot_update` with a failure callback: `failed` runs on the main thread with the reason
when the build can't be loaded, or when another update is already loading or waiting. There is no
success callback, because on success the new build has taken over the app.
`cx.on_hot_swap(&entity, |this, cx| ..)` runs in the old build just before that, once nothing can
delay it: the last moment to write something down.

```rust
use coffee::*;

struct Recorder {
    recording: bool,
    status: String,
}

impl View for Recorder {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col()
            .size_full()
            .p(16)
            .gap(10)
            .bg(rgb(0x1c1c22))
            .child(
                button(text(if self.recording { "Stop" } else { "Record" }))
                    .key("record")
                    .h(40)
                    .bg(rgb(0x0a84ff))
                    .on_click(|this: &mut Recorder, _, cx| {
                        this.recording = !this.recording;
                        cx.hold_hot_updates(this.recording);
                    }),
            )
            .child(text(if self.status.is_empty() { "Ready".to_string() } else { self.status.clone() }).key("status").color(rgb(0xffffff)))
            .child(
                button(text("Install update"))
                    .key("update")
                    .h(36)
                    .on_click(|this: &mut Recorder, _, cx| {
                        this.status = "Installing…".into();
                        let me = cx.entity::<Recorder>();
                        cx.install_hot_update_or("/Applications/Recorder.app/Contents/MacOS/Recorder.hot.dylib", move |reason, cx| {
                            me.update(cx, |this, _| this.status = format!("Update failed: {reason}"));
                        });
                    }),
            )
    }
}

coffee::app!(|cx| {
    let app = cx.new(Recorder { recording: false, status: String::new() });
    cx.on_hot_swap(&app, |this: &mut Recorder, _| println!("replaced by a new build; status was {:?}", this.status));
    cx.window(Window::new("Recorder").size(420, 220), app);
});
```


## 34. Hash a file and verify a signature

`sha256_file` streams the file
in chunks, `verify_ed25519` checks a 64-byte signature against a raw 32-byte public key, and
`open_aes256_gcm` opens a sealed box of 12-byte nonce, ciphertext and 16-byte tag with no
additional data (`None` if the tag or length is wrong).

```rust
use coffee::*;

struct Checksum {
    result: String,
}

impl View for Checksum {
    fn render(&mut self, _: &mut Cx) -> Node {
        col().p(16).gap(8)
            .child(text(&self.result).color(Color::WHITE))
            .child(
                button(text("Hash file")).key("hash").on_click(|this: &mut Checksum, _, _| {
                    let path = std::path::Path::new("/etc/hosts");
                    this.result = match coffee::crypto::sha256_file(path) {
                        Ok(digest) => {
                            let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
                            let checked = coffee::crypto::verify_ed25519(&[0u8; 32], hex.as_bytes(), &[0u8; 64]);
                            format!("{hex} ({checked})")
                        }
                        Err(error) => format!("error: {error}"),
                    };
                }),
            )
    }
}

coffee::app!(|cx: &mut Cx| {
    let view = cx.new(Checksum { result: "ready".to_string() });
    cx.window(Window::new("Checksum").size(420, 140), view);
});
```

## 35. A menu bar item with a native menu

`StatusItem::new().square().symbol("bookmark", "Shelf")` is a menu bar item as wide as the menu bar
is tall, showing an SF Symbol template whose accessibility description is "Shelf". `cx.status_menu`
builds its menu from Coffee's `Menu`; rows keep their shortcuts, separators and checks, and the
check follows `Shelf` as the menu opens. `cx.set_status_item_menu(id, menu)` replaces the whole menu
if its rows change. In a test run no item is installed on the real menu bar.

```rust
use coffee::*;

struct Shelf {
    grid: bool,
}

impl Shelf {
    fn toggle_grid(&mut self) {
        self.grid = !self.grid;
    }
}

impl View for Shelf {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col()
            .size_full()
            .p(16)
            .gap(8)
            .child(text("Shelf").size(18).bold())
            .child(text(if self.grid { "Grid on" } else { "Grid off" }).color(rgb(0x8e8e93)))
            .child(
                button(text("Toggle grid"))
                    .key("grid")
                    .on_click(|this: &mut Shelf, _, _| this.toggle_grid()),
            )
    }
}

coffee::app!(|cx: &mut Cx| {
    let shelf = cx.new(Shelf { grid: true });
    let menu = Menu::new("")
        .item("Settings…", "cmd-,", &shelf, |_: &mut Shelf, _, _| {})
        .separator()
        .item("Show Grid", "", &shelf, |this: &mut Shelf, _, _| this.toggle_grid())
        .checked(&shelf, |this: &Shelf| this.grid)
        .separator()
        .standard("Quit Shelf", "cmd-q", "terminate:");
    let id = cx.status_menu(StatusItem::new().square().symbol("bookmark", "Shelf"), menu);
    // Keep `id` (or a `StatusItemHandle::new(id)`) to replace the menu with
    // `cx.set_status_item_menu(id, new_menu)` or remove the item with `cx.remove_status_item(id)`.
    let _ = id;
    cx.window(Window::new("Shelf").size(420, 260), shelf);
});
```

## 36. A menu bar item with a panel

`cx.status_item(spec, |cx, id| view)` is the panel form: clicking the menu bar item toggles a
borderless panel hosting the Coffee view the closure builds. The view is the root of a window of its
own, named by `cx.status_item_popover_window(id)`, so `coffee --window N tree` and `shot` drive it.
It edits the app's entity, which outlives the panel; Escape closes it with `cx.close_status_item_popover`. With `.system_menu()` on the `StatusItem` the panel looks
and behaves as the system's own menu bar panels do, and its view is kept, not released, while it is closed;
a `cx.popover(..)` opened from it takes its own clicks and keys and closes with it.

```rust
use coffee::*;

struct Shelf {
    notes: Vec<String>,
}

impl View for Shelf {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col()
            .size_full()
            .p(16)
            .gap(8)
            .child(text("Shelf").size(18).bold())
            .child(text(format!("{} notes", self.notes.len())).color(rgb(0x8e8e93)))
    }
}

/// The panel's view. Closing the panel releases it, so the notes live in `shelf`.
struct Panel {
    shelf: Entity<Shelf>,
    id: StatusItemId,
    draft: String,
}

impl Panel {
    fn add(&mut self, cx: &mut Cx) {
        let note = std::mem::take(&mut self.draft);
        if !note.is_empty() {
            self.shelf.update(cx, |s, _| s.notes.push(note));
        }
    }
}

impl View for Panel {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let count = self.shelf.read(cx).notes.len();
        col()
            .self_start()
            .w(260)
            .p(12)
            .gap(8)
            .on_key("escape", |this: &mut Panel, _, cx| cx.close_status_item_popover(this.id))
            .child(text("Shelf notes").size(15).bold())
            .child(text(format!("{count} saved")).size(12).color(rgb(0x8e8e93)))
            .child(
                input(&self.draft)
                    .key("draft")
                    .placeholder("New note")
                    .on_change(|this: &mut Panel, e, _| this.draft = e.text.to_string()),
            )
            .child(
                button(text("Add"))
                    .key("add")
                    .on_click(|this: &mut Panel, _, cx| this.add(cx)),
            )
    }
}

coffee::app!(|cx: &mut Cx| {
    let shelf = cx.new(Shelf { notes: Vec::new() });
    let id = cx.status_item(
        StatusItem::new().symbol("bookmark", "Shelf").size(260, 150),
        move |cx, id| cx.new(Panel { shelf, id, draft: String::new() }),
    );
    let _ = id;
    cx.window(Window::new("Shelf").size(420, 260), shelf);
});
```

## 37. Open a WebSocket and echo messages

`coffee::websocket::Connect` opens a socket over the system's URL loading system and delivers
events on the main thread. Keep the returned `Socket` in your view: dropping it sends close code
1001 and stops events.

```rust
use coffee::websocket::{Connect, Event, Socket};
use coffee::*;

struct Echo {
    status: String,
    socket: Option<Socket>,
}

impl Echo {
    fn connect(&mut self, cx: &mut Cx) {
        let me = cx.entity::<Echo>();
        let socket = Connect::new("wss://example.com/socket")
            .header("Authorization", "Bearer token")
            .open(cx, move |event, cx| {
                me.update(cx, |this: &mut Echo, _| {
                    this.status = match event {
                        Event::Open => {
                            if let Some(socket) = &this.socket {
                                socket.send_text("hello");
                            }
                            "open".to_string()
                        }
                        Event::Text(text) => format!("got: {text}"),
                        Event::Binary(bytes) => format!("got {} bytes", bytes.len()),
                        Event::Closed { code, reason } => format!("closed {code}: {reason}"),
                        Event::Failed(failure) => match failure.http_status {
                            Some(status) => format!("failed: HTTP {status}"),
                            None => format!("failed: {}", failure.message),
                        },
                    };
                });
            });
        self.socket = Some(socket);
    }
}

impl View for Echo {
    fn render(&mut self, _: &mut Cx) -> Node {
        col().p(16).gap(8)
            .child(text(&self.status).color(Color::WHITE))
            .child(button(text("Connect")).key("connect").on_click(|this: &mut Echo, _, cx| this.connect(cx)))
    }
}

coffee::app!(|cx: &mut Cx| {
    let view = cx.new(Echo { status: "ready".to_string(), socket: None });
    cx.window(Window::new("Echo").size(320, 160), view);
});
```

## 38. Open at login, and a Dock icon only while a window is up

Shelf waits in the background: opened at login it shows nothing, and it has a Dock icon only while
its settings window is up. Opening it again brings the window back
(`on_reopen`). To start with no Dock icon at all, set `LSUIElement` to true in the bundle's
Info.plist:

```toml
[package.metadata.coffee]
info-plist = "bundle/Info.plist"   # <key>LSUIElement</key><true/>
```

Try the login item and `LSUIElement` in the built app (`coffee build --release`): both belong to the
app bundle.

```rust
use coffee::*;

struct Settings {
    login: LoginItem,
    error: Option<String>,
}

impl Settings {
    /// The user can change it in System Settings, so it is read again on coming back.
    fn read(&mut self, cx: &mut Cx) {
        self.login = cx.login_item();
    }
}

impl View for Settings {
    fn render(&mut self, _: &mut Cx) -> Node {
        let registered = matches!(self.login, LoginItem::On | LoginItem::NeedsApproval);
        let note = match (&self.error, self.login) {
            (Some(error), _) => error.as_str(),
            (None, LoginItem::NeedsApproval) => "Allow Shelf in System Settings > General > Login Items.",
            (None, LoginItem::Unavailable) => "Opening at login needs the built app.",
            _ => "",
        };
        col()
            .size_full()
            .p(20)
            .gap(12)
            .bg(rgb(0x1c1c1e))
            .child(native::checkbox("Open Shelf at login", registered).key("login").on_change(|this: &mut Settings, e, cx| {
                this.error = cx.set_login_item(e.value > 0.5).err();
                this.read(cx);
            }))
            .child(text(note).size(11).color(rgb(0x8e8e93)))
    }
}

/// Not a view, so it lives as long as the app.
struct Life {
    settings: Option<WindowId>,
}

impl Life {
    fn open(&mut self, cx: &mut Cx) {
        if let Some(id) = self.settings {
            return cx.activate_window(id);
        }
        cx.set_dock_icon(true);
        let settings = cx.new(Settings { login: cx.login_item(), error: None });
        cx.on_activate(&settings, Settings::read);
        let id = cx.window(Window::new("Shelf Settings").size(420, 130), settings);
        let life = cx.entity::<Life>();
        cx.on_window_closed(id, &life, |this: &mut Life, cx| {
            this.settings = None;
            // Takes effect once the window has finished closing.
            cx.set_dock_icon(false);
        });
        self.settings = Some(id);
    }
}

coffee::app!(|cx| {
    cx.stay_open_without_windows();
    let life = cx.new(Life { settings: None });
    // Only known once launched: opened by hand it shows the window, opened at login it doesn't.
    cx.on_launched(&life, |this: &mut Life, _, cx| {
        if !cx.opened_at_login() {
            this.open(cx);
        }
    });
    cx.on_reopen(&life, Life::open);
});
```

## 39. Read and write JSON

Parse complete JSON, inspect its fields, then write it back without losing Unicode or object order.

```rust
use coffee::json::Value;

fn main() {
    let value = Value::parse(r#"{"name":"Shelf","enabled":true,"items":[1,2]}"#).unwrap();
    assert_eq!(value.get("name").and_then(Value::as_str), Some("Shelf"));
    assert_eq!(value.get("enabled").and_then(Value::as_bool), Some(true));
    assert_eq!(Value::parse(&value.to_string()).unwrap(), value);
}
```

## 40. Signed updates with first-frame state

Add `instant-coffee-update = "0.1"` to the dependencies. The bundle's `CFBundleVersion` is `41`, the same as
`Config::build`. The exported state is the first frame's content, not a document id that would have to be
fetched again. [ship.md](ship.md#in-app-updates) covers keys, manifests and the feed.

```rust
use coffee::*;
use coffee_update::{Config, Updater};
use std::time::Duration;

struct Document {
    updates: Entity<Updater>,
    draft: String,
}

impl View for Document {
    fn render(&mut self, cx: &mut Cx) -> Node {
        col().size_full().p(16).gap(8)
            .child(editor(&self.draft).grow().on_change(|this: &mut Document, e, _| {
                this.draft = e.text.to_string();
            }))
            .child(text(format!("{:?}", self.updates.read(cx).state())))
    }
}

coffee::app!(|cx: &mut Cx| {
    let updates = Updater::new(Config {
        feed: "https://updates.example.com/editor/feed",
        app: "Editor",
        public_key: "REPLACE_WITH_THE_BASE64_RELEASE_PUBLIC_KEY",
        build: 41,
    }, cx);
    let draft = cx.hot_state()
        .and_then(|bytes| String::from_utf8(bytes.to_vec()).ok())
        .unwrap_or_default();
    let document = cx.new(Document { updates, draft });
    cx.on_hot_export(&document, |doc, _| doc.draft.as_bytes().to_vec());
    let window = cx.window(Window::new("Editor").size(600, 400), document);
    cx.draw_now(window); // state is restored and this simple editor has drawn a working frame
    updates.update(cx, |u, cx| {
        u.healthy(cx); // apps with asynchronous services wait until those are working too
        u.check_every(Some(Duration::from_secs(6 * 60 * 60)), cx);
    });
    updates.update(cx, |u, _| u.on_restart(|_cx| true)); // optionally save idle app state here
    // Wire your existing update commands to check(), download() and install(), and a "Not now" to
    // install_at_next_launch(). An update that can't load live waits for the next launch too. Around any
    // critical asynchronous operation, call set_busy(true, cx), then false when it completes.
    // While busy, both hot handoff and restart/disk replacement wait without polling.
});
```

When `refused()` is true, the download didn't pass its checks and the running version is unchanged; tell the user so, since trying again won't help until a new release.

## 41. A list reordered by dragging

Later siblings draw on top and take the pointer, so the row being dragged is added last. Its key
stays the same, so the drag goes on while it moves among its siblings. The other rows spring to
their new slots, the lifted one follows the pointer with no spring, and springs home on release.
A press can catch a row still on its way, so the lift starts from where `cx.anchor` says the row is
painted, not from its slot.

```rust
use coffee::*;

const ROW: f32 = 32.0;

struct Lifted {
    name: &'static str,
    /// Where the pointer was when the row's top was at 0.
    grab: f32,
    top: f32,
}

struct Tracks {
    names: Vec<&'static str>,
    lifted: Option<Lifted>,
}

impl Tracks {
    fn row(&self, name: &'static str, top: f32, lifted: bool) -> Node {
        row()
            .key(name)
            .absolute()
            .left(0)
            .right(0)
            .top(top)
            .h(ROW)
            .px(12)
            .items_center()
            .bg(rgb(if lifted { 0x3a3a3e } else { 0x232326 }))
            .transition(if lifted { Spring::NONE } else { Spring::SNAPPY })
            .on_drag(move |this: &mut Tracks, e, cx| this.drag(name, e, cx))
            .child(text(name).color(Color::WHITE))
    }

    fn drag(&mut self, name: &'static str, e: &Event, cx: &mut Cx) {
        let Some(from) = self.names.iter().position(|n| *n == name) else { return };
        match e.phase {
            Phase::Began => {
                let (Some(row), Some(list)) = (cx.anchor(name), cx.anchor("tracks")) else { return };
                let top = row.y - list.y;
                self.lifted = Some(Lifted { name, grab: e.window_pos.y - top, top });
            }
            Phase::Changed => {
                let Some(lifted) = &mut self.lifted else { return };
                lifted.top = e.window_pos.y - lifted.grab;
                let to = (lifted.top / ROW).round().max(0.0) as usize;
                let to = to.min(self.names.len() - 1);
                let moved = self.names.remove(from);
                self.names.insert(to, moved);
            }
            _ => self.lifted = None,
        }
    }
}

impl View for Tracks {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let lifted = self.lifted.as_ref();
        let resting = self.names.iter().enumerate().filter(|(_, name)| lifted.is_none_or(|l| l.name != **name));
        let list = col()
            .key("tracks")
            .h(ROW * self.names.len() as f32)
            .children(resting.map(|(i, name)| self.row(name, i as f32 * ROW, false)))
            .children(lifted.map(|l| self.row(l.name, l.top, true)));
        col().size_full().bg(rgb(0x1e1e21)).p(16).child(list)
    }
}

coffee::app!(|cx| {
    let names = vec!["Blue in Green", "Naima", "Peace Piece", "So What", "Round Midnight"];
    let tracks = cx.new(Tracks { names, lifted: None });
    cx.window(Window::new("Tracks").size(320, 240), tracks);
});
```

## 42. A card and a seal that come out of a blur

`.content_blur`, `.scale`, `.rotate`, `.tilt_x` and `.offset` take a node and everything in it as one
picture. Layout doesn't change, so the card keeps its place while it rises the last 6 points and the
button under it never moves. Each ends on its resting value, where the node draws directly again.

```rust
use coffee::*;

struct Membership {
    active: bool,
}

impl View for Membership {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let on = self.active;
        // The value while it's away, and the one it rests at.
        let ease = |away: f32, rest: f32| if on { rest } else { away };
        let seal = symbol("checkmark.seal.fill")
            .key("seal")
            .size(44)
            .color(rgb(0x30d158))
            .content_blur(ease(4.0, 0.0))
            .opacity(ease(0.0, 1.0))
            .rotate(ease(-135.0, 0.0))
            .scale(ease(0.4, 1.0))
            .transition(Spring::BOUNCY);
        let card = col()
            .key("card")
            .w(240)
            .p(16)
            .gap(4)
            .rounded(12)
            .bg(rgb(0x2c2c2e))
            .offset(0, ease(6.0, 0.0))
            .content_blur(ease(4.0, 0.0))
            .opacity(ease(0.0, 1.0))
            .transition(Spring::SMOOTH)
            .child(text("Studio membership").bold())
            .child(text("Active on this Mac").color(rgb(0x98989d)));
        // Swings up from edge-on, growing from its bottom edge.
        let note = text("Thank you")
            .key("note")
            .color(rgb(0x98989d))
            .tilt_x(ease(90.0, 0.0))
            .scale_from(ease(0.5, 1.0), Anchor::Bottom)
            .transition(Spring::SNAPPY);
        col()
            .size_full()
            .items_center()
            .justify_center()
            .gap(16)
            .bg(rgb(0x1c1c1e))
            .child(seal)
            .child(card)
            .child(note)
            .child(
                button(text(if on { "Deactivate" } else { "Activate" }))
                    .px(12)
                    .py(6)
                    .rounded(6)
                    .on_click(|this: &mut Membership, _, _| this.active ^= true),
            )
    }
}

coffee::app!(|cx| {
    let app = cx.new(Membership { active: false });
    cx.window(Window::new("Membership").size(360, 320), app);
});
```

## 43. A spinner

`.spin(seconds)` turns a node's picture for as long as it's shown, with no `next_frame` and no render. Keep what's
painted after it clear of the circle it sweeps, and the system turns it on a Mac at no frames ([effects](reference.md#node-methods)).
For a mark that fades where it is, `.breathe(2.0, 0.4)` takes it to 0.4 of its opacity and back every two seconds on
the same terms, with only its own box to keep clear.

```rust
use coffee::*;

struct Working;

impl View for Working {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        let arc = canvas(|c, b| {
            let mut ring = Path::new();
            ring.arc(pt(b.x + b.w / 2.0, b.y + b.h / 2.0), 12.0, 0.0, 4.5);
            c.stroke_with(&ring, &Stroke::new(3).cap(Cap::Round), rgb(0x0a84ff));
        });
        col().size_full().items_center().justify_center().bg(rgb(0x1c1c1e)).child(arc.w(32).h(32).spin(1.0))
    }
}

coffee::app!(|cx| {
    let app = cx.new(Working);
    cx.window(Window::new("Working").size(240, 160), app);
});
```

## 44. A floating panel, and an app that outlives its windows

A panel stays out of the way: `.panel().floating()` opens above normal windows and hides
while the app is in the background, and `.activate(false)` leaves key with the document.
The hooks are for the app itself. They go on an entity that isn't a view, which closing
windows doesn't release.

```rust
use coffee::*;

struct Inspector {
    count: u32,
}

impl View for Inspector {
    fn render(&mut self, _: &mut Cx) -> Node {
        col().size_full().bg(rgb(0x2c2c2e)).p(12).child(text(format!("{} opened", self.count)).color(rgb(0xf5f5f7)))
    }
}

struct Doc {
    inspector: Option<WindowId>,
}

impl Doc {
    fn toggle_inspector(&mut self, cx: &mut Cx) {
        if let Some(id) = self.inspector.take() {
            cx.close_window(id);
            return;
        }
        let root = cx.new(Inspector { count: 1 });
        let window = Window::new("Inspector").panel().floating().resizable(false).minimizable(false).activate(false).size(240, 120);
        self.inspector = Some(cx.window(window, root));
    }
}

impl View for Doc {
    fn render(&mut self, _: &mut Cx) -> Node {
        col()
            .size_full()
            .bg(rgb(0x1c1c1e))
            .p(16)
            .on_key("cmd-i", |this: &mut Doc, _, cx| this.toggle_inspector(cx))
            .child(button(text("Inspector")).p(8).on_click(|this: &mut Doc, _, cx| this.toggle_inspector(cx)))
    }
}

fn open_document(cx: &mut Cx) {
    let doc = cx.new(Doc { inspector: None });
    cx.window(Window::new("Document").size(500, 360), doc);
}

/// Not a view, so it lives as long as the app.
struct Life;

coffee::app!(|cx| {
    cx.stay_open_without_windows();
    let life = cx.new(Life);
    cx.on_open_urls(&life, |_: &mut Life, urls, cx| {
        println!("asked to open {urls:?}");
        open_document(cx);
    });
    cx.on_reopen(&life, |_: &mut Life, cx| open_document(cx));
    cx.on_quit(&life, |_: &mut Life, _| println!("saved"));
    open_document(cx);
});
```
