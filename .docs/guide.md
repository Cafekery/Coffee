# Building apps with Coffee

How to set up, think, structure, run and check a Coffee app, and the mistakes to avoid.
[reference.md](reference.md) lists every API. [recipes.md](recipes.md) has complete programs for
common screens. [ios.md](ios.md), [web.md](web.md) and [ship.md](ship.md) cover iPhone, the browser
and releases.

## Setup

The package on crates.io is `instant-coffee`. The library is `coffee`, so code says `use coffee::*;`.
`coffee` on crates.io is an unrelated project: never write `coffee = "0.1"`.

You need an Apple Silicon Mac with macOS 14 or later and Rust from <https://rustup.rs>. iOS builds
also need Xcode. The browser build runs on any system.

```sh
cargo install instant-coffee        # installs the `coffee` command
rustup toolchain install nightly    # `coffee dev` compiles with nightly and its cranelift backend
rustup component add rustc-codegen-cranelift-preview --toolchain nightly
coffee new myapp && cd myapp && coffee dev
```

`cargo build`, `cargo run` and `coffee build --release` use stable Rust.

**A new app.** `coffee new myapp` writes `Cargo.toml`, `src/main.rs`, and the files for coding agents
that point back at these docs. `--ios` adds the iOS bundle keys, an icon and an asset catalogue.

**An existing crate.** Add two sections to `Cargo.toml`:

```toml
[dependencies]
instant-coffee = "0.1"

[profile.dev.package.instant-coffee]
opt-level = 1
```

The profile section optimizes Coffee in debug builds, so frames are fast while your code still
compiles quickly.

**From a checkout** of <https://github.com/Cafekery/Coffee>:

```sh
cargo install --path crates/coffee
```

```toml
[dependencies]
instant-coffee = { path = "/path/to/Coffee/crates/coffee" }
```

`coffee new` uses the checkout the command was built from, or the one `$COFFEE_PATH` names.

**Over ssh:** build and run on a Mac from another machine, in a scratch directory. Nothing below
needs the screen.

**Browser.** `coffee` doesn't build for the browser. Add the Wasm target and compile the app's library
with cargo: see [web.md](web.md).

Coffee has no third-party dependencies. Its optional Cargo features are in the
[reference](reference.md#cargo-features).

## License and credit

Coffee is free for any app, paid or closed source, under [its license](../LICENSE). Two rules matter to an app:

- Say "Made with Coffee" and give <https://instant.coffee> on a public page about the app, such as its website, store page or README, where people find it without buying or downloading anything.
- Leave in the line Coffee puts in every build, `Made with Coffee <version> by Noah and Jace (https://instant.coffee)`. With it there, a built app needs no other license file.

Don't publish Coffee on its own, or build another UI framework from its code.

## The loop

```sh
coffee dev                 # build, launch, and on every save patch the running app (state kept)
coffee tree --depth 4      # what's on screen: every node, its frame, its key, its handlers
coffee shot /tmp/a.png     # the window as the GPU drew it, then look at the PNG
coffee click 120 241       # drive it: click, type, key, scroll, move, rightclick, menu
coffee build --release     # one static binary in a signed .app
```

- **Patch vs restart:** a save that only changes function bodies is patched into the
  running app, with state kept. If a type's definition changes, the app restarts with
  fresh state and `coffee dev` prints which type.
- **What a patch keeps:** entities, `thread_local!`s, `static` atomics and once-cells
  (`OnceLock`, `LazyLock`), and the Objective-C classes an app defines with objc2's
  `define_class!` (their method bodies patch too). A `static` lock or `static mut` starts
  fresh in each patched build, so keep state in entities; `coffee dev` lists those on the
  first patch. Closures made once (setup's timers, a menu bar built once) keep their code
  until a restart; give menus and toolbars as functions (`cx.menus_from`, `cx.toolbar_from`)
  and a patch builds them again.
- **When `coffee dev` doesn't apply:** apps with their own `fn main()` instead of
  `coffee::app!` build and run with plain `cargo run`.
- **Several windows:** commands act on the key window unless you add `--window N`, a
  number from `coffee windows`. `coffee --window 2 shot /tmp/b.png` shoots that window.
- **Debug builds** always open the inspector socket the CLI talks to.
- **Release builds** open it only with `COFFEE_INSPECT=1`.
- **Several apps running:** the CLI talks to `--pid N`, else `$COFFEE_PID`, else
  the app `coffee dev` runs for the current package, else the newest app. With more
  than one running, set `export COFFEE_PID=$(pgrep -nx myapp)`.
- **Shipping:** [ship.md](ship.md) covers release builds, signing, notarizing and updates.

**Verify by driving, not by compiling.** A change is done when you've made it happen
in the running app and checked the result: a `coffee tree` showing the new state,
plus a `coffee shot` you actually looked at. `coffee shot` is the source of truth for
pixels. `screencapture` doesn't work over ssh, so use `coffee shot` instead, and
`coffee shot --composited` for what AppKit draws around Coffee's content (vibrancy, a
toolbar, glass, the window's corners). For motion, `coffee record demo.mov --seconds 15`
films the window the same way, with no screen recording permission.

## iOS

The same crate runs on an iPhone, with the same tree, entities, keys and handlers.
`coffee new myapp --ios`, then `coffee ios dev`. [ios.md](ios.md) covers simulators, devices,
signing, layout, touch and the `.ipa`.

## The model

Five words: entity, view, node, event, key.

```rust
use coffee::*;

struct Tasks {
    draft: String,
    items: Vec<String>,
}

impl View for Tasks {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col().size_full().p(16).gap(12).bg(rgb(0x161618))
            .child(input(&self.draft).key("draft").placeholder("New task")
                .h(28).px(8).rounded(6).bg(rgb(0x2c2c2e))
                .on_change(|this: &mut Tasks, e, _| this.draft = e.text.to_string())
                .on_key("enter", |this: &mut Tasks, _, _| this.add()))
            .child(list(self.items.len()).key("tasks").grow().item_height(28)
                .item(|this: &Tasks, i| {
                    row().h(28).items_center()
                        .child(text(&this.items[i]).grow().truncate())
                        .child(button(text("Done")).px(6).rounded(4)
                            .on_click(move |this: &mut Tasks, _, _| { this.items.remove(i); }))
                }))
    }
}

impl Tasks {
    fn add(&mut self) {
        if !self.draft.is_empty() {
            self.items.push(std::mem::take(&mut self.draft));
        }
    }
}

coffee::app!(|cx| {
    let root = cx.new(Tasks { draft: String::new(), items: Vec::new() });
    cx.window(Window::new("Tasks").size(420, 560), root);
});
```

Text is white and 13 pt by default and doesn't inherit color or size from its parent, so set
both on the text node itself.

### Entity

State Coffee owns. `let e = cx.new(value)` returns an `Entity<T>`, a `Copy` handle.
`e.read(cx)` borrows the value and `e.update(cx, |t, cx| ..)` changes it. A view that reads an
entity while rendering re-renders when that entity changes. You never subscribe.

### View

An entity whose type implements `View`, a trait with one method,
`fn render(&mut self, cx: &mut Cx) -> Node`. Render is called only when something it read
changed. Embed a view in another with `view(&entity)`.

### Node

A plain value describing UI, built by a free function and styled with chained methods. You return
a fresh tree every render.

| kind | built with | for |
|---|---|---|
| box | `row()` `col()` `stack()` `spacer()` `button(node)` | layout and backgrounds |
| text | `text(value)` | any `impl Display` |
| rich text | `rich([span("a"), span("b").bold()])` | one paragraph in several styles; `span(..)` sets colour, size, font, weight, background, underline, strike or cursor, and `e.span` says which piece was clicked |
| image | `image(path_or_bytes)` `symbol("folder")` | pictures, PDFs and SF Symbols |
| input | `input(&value)` `editor(&value)` | one line or many lines of editable text |
| list | `list(n).item_height(h).item(..)` or `list(n).item_heights(\|this: &V, i\| h_i).item(..)` `masonry(n).column_width(w).item_aspect(..).item(..)` | big collections; only visible items are built |
| view | `view(&entity)` | another view |
| canvas | `canvas(\|c: &mut Canvas, bounds: Rect\| ..)` | you paint |
| native | `native::switch(on)` `native::slider(v, 0.0..=1.0)` `native::popup(&["A", "B"], 0)` and [more](reference.md#nodes) | system controls, on macOS and iOS |

Children go in with `.child(node)` and `.children(iterator)`. A `&str` or `String` isn't a node:
wrap it in `text(..)`.

Layout is flexbox plus `.absolute()`, which places a child against its parent. Text measures
itself. The style methods, in points:

| for | methods |
|---|---|
| size | `w h size_full w_full h_full w_frac h_frac min_w min_h max_w max_h aspect` |
| flex | `grow shrink wrap gap gap_x gap_y`, `items_start` `items_center` `items_end` `items_stretch`, `justify_start` `justify_center` `justify_end` `justify_between`, `self_start` `self_center` `self_end` |
| spacing | `p px py pt pr pb pl`, `m mx my mt mr mb ml` |
| position | `absolute top right bottom left inset center_x center_y` |
| overflow | `clip scroll_y scroll_x scroll` (scroll containers need a `.key`), `indicators` |
| look | `bg border border_t border_r border_b border_l rounded rounded_full opacity shadow backdrop_blur cursor` |
| effects | `content_blur scale rotate tilt_x offset spin breathe`, on the node and all in it; layout stays |
| text | `color size font weight bold medium italic mono tracking line_height text_center text_end truncate lines` |
| images | `fill` (cover and crop, the default), `contain`, `stretch` |
| state | `.hover(\|n\| ..)` `.active(\|n\| ..)` `.when(cond, \|n\| ..)` `.transition(Spring::SNAPPY)` |

`.size(..)` on a node is the text size. A box takes `.w(..)` and `.h(..)`.
The full list is in [reference.md](reference.md#node-methods).

### Event

Handlers are closures on nodes, all with the same shape:
`|this: &mut MyView, e: &Event, cx: &mut Cx|`. `this` is the view that rendered the node. After a
handler runs, its view re-renders. You never notify anything.

| handler | fires | read |
|---|---|---|
| `on_click` | the button comes up on the node | `e.clicks` (2 on a double-click), `e.mods` |
| `on_press` | the button goes down | `e.pos`, `e.mods` |
| `on_right_click` | right click, or a long press on iOS | `e.pos` |
| `on_hover` | the pointer enters or leaves | `e.value` 1 or 0 |
| `on_move` | the pointer moves over the node | `e.pos` |
| `on_drag`, `on_drag_over`, `on_drop` | a drag from this node; a drag over it; a drop on it | `e.phase`, `e.pos`, `e.paths` |
| `on_change` | an input or native control changes | `e.text` or `e.value` |
| `on_commit` | Enter in an `input`, or focus leaving an edited field | `e.text` |
| `on_focus`, `on_blur` | a keyed node gains or loses focus | |
| `on_key("cmd-f", ..)`, `on_key_up`, `on_any_key` | keys | `e.repeat`, `e.text`, `e.mods` |
| `on_scroll`, `on_wheel`, `on_pinch` | a scroller moved; raw wheel events; a pinch | `e.delta`, `e.phase`, `e.value` |

A key chord is modifiers (`cmd shift alt ctrl`, any order) joined by `-`, then one character or one of
`enter tab space backspace delete escape left right up down home end pageup pagedown f1`–`f12`:
`"escape"`, `"shift-cmd-o"`. A misspelled chord panics in debug builds with the right name.
`on_key` fires when focus is inside its node, innermost first. With nothing focused, only the
window's root node sees keys, so app-wide keys go on the root.

### Key

`.key("name")` gives a node an identity across renders. Scroll position, caret, selection, focus and
animations are stored against it, and stay while the node is out of the tree. Keys belong to their
window: two windows can both use `"list"` and each gets its own.

### Everything else

Methods on `Cx`, `Window`, `Menu` or a node. The ones most apps need:

| to | call |
|---|---|
| open a window | `cx.window(Window::new("Title").size(800, 600), root)` |
| work in the background | `cx.spawn(&cx.entity(), move \|\| work(), \|this: &mut V, result, cx\| ..)` |
| wait or repeat | `cx.after(duration, &cx.entity(), \|this: &mut V, cx\| ..)`, `cx.every(..)`; keep the `Timer` or `.detach()` it |
| show a context menu | `cx.context_menu(Menu::new("").action("Delete", \|this: &mut V, e, cx\| ..))` in `on_right_click` |
| set the menu bar | `cx.menus(vec![Menu::app(), Menu::new("File").item("New", "cmd-n", &root, \|this: &mut V, e, cx\| ..), Menu::edit(), Menu::window()])` |
| move focus | `cx.focus("key")`, `cx.blur()` |
| scroll | `cx.scroll_to("key", pt(0.0, 0.0), true)` |
| pick or save a file | `cx.open_panel(OpenPanel::files(), &cx.entity(), \|this: &mut V, e, cx\| ..)`, `cx.save_panel(..)`; read `e.paths` |
| ask | `cx.alert(Alert::new("Delete it?").button("Delete").button("Cancel"), &cx.entity(), \|this: &mut V, e, cx\| ..)`; read `e.button` |
| follow dark mode | `cx.is_dark()` in render |
| save on quit | `cx.on_quit(&root, \|this: &mut V, cx\| ..)` |
| open a web page | `cx.open_url("https://example.com")` |

## Structuring an app

- **One root view per window.** Put the app's state in the root view's struct, and
  split rendering across `impl MyApp` blocks in several files (`sidebar.rs`,
  `toolbar.rs`, ...), each with its own `fn sidebar(&self) -> Node`.
- **A window you open at runtime is the same as the first one.** `let id =
  cx.window(Window::new("Doc"), cx.new(Doc::new()))` works from any handler. Give it
  its own root view. State that several windows share goes in an entity that isn't a
  view, read with `e.read(cx)` from each window's render.
- **A closed window takes its root and the views only it shows with it.** Whatever
  else still holds their handles should check `entity.is_alive(cx)`. Handlers, timers,
  spawn results and messages aimed at them already do nothing. Entities that aren't
  views stay until you `cx.release` them: use `cx.on_window_closed` to clean up.
- **Make a separate view (`view(&entity)`) only for something that updates on its
  own schedule,** like a clock or a live readout. A child view re-renders alone, so
  its ticks don't re-render the parent. A parent that hands it state from its own
  render (its size, a setting) uses `child.update_if(cx, |c, _| c.set(x))` with a
  setter that returns whether the value changed, so the parent's renders don't
  re-render the child too.
- **State changes happen in handlers and methods, never in `render`.** Render reads
  state and returns nodes.
- **Derived data (filtered lists, sorted orders) is computed when its inputs change**
  (in the handler or a method like `refilter()`) and stored in the view. Render
  shouldn't redo it every time.
- **Data from outside (file scans, network, decoding) arrives through
  `cx.spawn(..)` or a `channel()`.** Never block the main thread. A thread of your own that
  loops for as long as the app wants its messages returns once `tx.is_closed()`.
- **Save in the background, soon after a change.** Keep the `Timer` from `cx.after` in the view:
  replacing it drops the last one, so only the last change in a burst writes. Copy what you save into
  `cx.spawn`, and write once more in `cx.on_quit`, which must finish before it returns. On a Mac an
  app's files go in `$HOME/Library/Application Support/<name>`; create the folder first.

```rust
use coffee::*;
use std::{path::PathBuf, time::Duration};

struct Doc {
    file: PathBuf,
    body: String,
    save: Option<Timer>,
}

impl Doc {
    fn changed(&mut self, cx: &mut Cx) {
        self.save = Some(cx.after(Duration::from_millis(500), &cx.entity(), |this: &mut Doc, cx| {
            let (file, body) = (this.file.clone(), this.body.clone());
            cx.spawn(&cx.entity(), move || std::fs::write(file, body), |_: &mut Doc, result, _| {
                if let Err(error) = result {
                    eprintln!("not saved: {error}");
                }
            });
        }));
    }
}
```

- **A list has no selection of its own.** Keep the selected id in the view, style that row with
  `.when(..)`, set it in the row's `on_press`, and move it with `on_key("up", ..)` and
  `on_key("down", ..)` on the root. To keep the selected row on screen, compare its top
  (`i as f32 * item_height`) with `cx.scroll_offset("list").y` and the height of
  `cx.anchor("list")`, then `cx.scroll_to("list", pt(0.0, y), false)`.
  [Recipe 1](recipes.md#1-master-detail-with-search-and-keyboard-navigation) is a whole program.
- **A settings window is `instant-coffee-settings`.** It draws a System Settings style window
  from declared pages, sections and rows: see [ship.md](ship.md#a-settings-window).

## Rules that keep apps fast and correct

1. **Big collections go in `list` or `masonry`.** They only build the visible items.
   Rows that differ in height use `.item_heights(..)`. Never put thousands of nodes in a
   `col().scroll_y()`.
2. **Key every input, list, scroll container, and animated node.** Coffee warns when
   you forget, but only when it renders.
3. **Item builders take `&V`, not `&mut V`.** `.item(|this: &MyApp, i| ..)` builds a
   row from state. Handlers inside the row take `&mut MyApp` as usual.
4. **Your own handle is `cx.entity()`.** Anything that calls a view back later
   (`cx.spawn`, `cx.after`, `cx.every`, `cx.open_panel`, `cx.on_message`) takes an
   `&Entity<V>`. Inside the view's render, handlers or callbacks, pass `&cx.entity()`.
   In setup, use the entity `cx.new` returned.
5. **Move data into handlers.** Closures are `'static`, so capture indices or ids by
   value (`move |this: &mut App, _, _| this.open(i)`), not references into `self`.
6. **The handler's `this` type must be the view that rendered the node.** A node
   built in `Sidebar`'s render takes `this: &mut Sidebar`. Getting it wrong panics
   with the fix in the message.
7. **Something moving that isn't a style goes through `cx.next_frame(&cx.entity())`.**
   Call it from render while it moves, and stop calling it when it settles. For style
   values (size, color, opacity, blur, scale, rotation, offset), `.transition(Spring::SNAPPY)` is simpler and needs
   no code. Don't use `cx.every` to animate: it isn't in step with the display. A view that
   runs its own physics over hundreds of nodes (a photo wall's camera) can skip rebuilding
   them while they only move: put them in a keyed box, `cx.slide("layer", offset)` it, and
   return `keep()` from render until what's on screen changes. What only turns or fades
   for as long as it's shown needs no `next_frame`: `.spin(1.0)` turns a spinner and
   `.breathe(2.0, 0.4)` fades a status mark to 0.4 and back.
8. **No blocking calls on the main thread.** That includes file reads of more than a
   few KB, sleeps, and waiting on channels. Use `cx.spawn`.
9. **Images:** pass paths or bytes to `image(..)`. Coffee decodes in the background
   at the drawn size and evicts what's offscreen. Don't decode images yourself. Icons are PDFs
   (drawn sharp at any size) with `.tint(color)`, not a PNG per size and colour.
   On Mac and iOS, `cx.set_image_cache_budget(bytes)` changes the default 256 MiB soft budget.
10. **Fonts:** use `Font::family`, `Font::postscript` or `Font::file`. They're cheap
   handles, and Coffee loads, caches and evicts the fonts. Don't cache them yourself.
11. **Measure performance.** On a release build started with `COFFEE_INSPECT=1`, run
   `coffee perf --frames 240` (full re-renders) or
   `coffee perf --frames 240 --scroll KEY` (scrolling). A frame's budget at 60 Hz is
   16.7 ms.

## Things agents get wrong

- **Image sizing.** An image's box comes from layout, not from the file's pixels.
  `.fill()` covers and crops (the default), `.contain()` letterboxes, and
  `.stretch()` distorts. Give the image a size, or let flex size it (`.grow()`,
  `w_full().h_full()`).
- **Key chord names.** Use `"escape"` (not `esc`), `"enter"`, `"left"`,
  `"shift-cmd-o"`. A wrong name panics in debug with the right one. The full list is
  under [Event](#event).
- **Which keys reach handlers.**
  - With nothing focused, only the root node's `on_key` handlers see keys, so put
    app-wide keys on the root. A main view that should keep the keys whenever no field has
    them (a photo grid, a document) calls `cx.default_focus("grid")` once: clicks elsewhere
    and `cx.blur()` hand focus back to it.
  - A focused single-line input keeps the keys it edits with (letters, left/right,
    backspace, ...) and passes on enter, tab, up/down, page up/down and escape. Tab and
    Shift-Tab, if no `on_key` takes them, move focus to the next or previous input
    (`cx.focus_next()`, `cx.focus_previous()`): the input left commits, the one reached has
    its text selected. `cx.focus_range("key", 1..3)` selects just that byte range of a Coffee
    input instead of all its text, clamped to the text and onto character boundaries.
  - Clicking anything that isn't an input clears focus, or hands it back to the
    `cx.default_focus` view.
  - A button next to an input can add text where the input's caret was, although a click on the
    button took the keyboard: `cx.insert_text("field", token)` pastes over the selection or at the caret
    and returns the new text, which the view stores as the input's value.
  - ⌘A, ⌘C, ⌘V, ⌘Z and the rest of `Menu::edit()` go to the focused text field, and with
    none focused to your `on_key("cmd-a")` (and the rest) if you bind them. ⌘Z and ⇧⌘Z in a
    field with nothing to undo or redo are your rows' too, so a field just tabbed into leaves
    them to the document.
- **Showing a child only while its parent is hovered.** `.hover(..)` restyles the
  hovered node itself. For a child that appears on hover, track it yourself:
  `on_hover` sets `self.hovered = Some(i)` (or `None`), then build the child with
  `.when(self.hovered == Some(i), ..)`.
- **Press or click.** `on_click` fires on the way up. For what happens as the
  button goes down (selecting a row, focusing a list), use `on_press`: it stops nothing,
  so the click and the drag still happen. Clicking a non-input clears focus before
  `on_press` runs, so `cx.focus("list")` in it sticks.
- **Reading ahead of a click.** With the `preheat` Cargo feature, on a Mac, put
  `.key(id).on_preload(..)` beside `on_click`. Start the read on `Phase::Began`, call
  `cx.preloaded(id)` when it finishes (even on error), and stop it on `Phase::Cancelled`. The
  click must work without a preload, too. Reads only: never play, buy, delete, mark as read or
  sign out.
- **Holding a key is `on_key` and `on_key_up`.** `on_key("space", ..)` fires on the press and on
  every auto-repeat after it, with `e.repeat` true for those, so a handler that should run once
  returns early on `e.repeat`. `on_key_up("space", ..)` fires when it comes up, for a key that went
  down in the window, so hold-space-to-pan sets the tool in one and clears it in the other. It
  matches the chord the key went down with, so letting go of shift first doesn't lose
  `on_key_up("shift-a", ..)`. A window that stops being key while the key is down gets the key-up
  then, since the real one goes to another app. Drive it with `coffee key --down space`, then
  `coffee key --up space`.
- **Committing a field is `on_commit`.** `on_change` runs on every keystroke; `on_commit` runs once
  when the user is done: Enter in an `input` (which then keeps the key), or focus leaving an
  `input` or `editor` that was edited. Apply the value there (rename a layer, set a number) and
  keep `on_change` for the live text. `on_focus` and `on_blur` are on any keyed node that takes
  focus, so a rename field can start editing on focus and stop on blur; focus given with
  `cx.focus("rename")` to a node the next render adds is announced after that render's frame.
- **The caret and selection belong to the field.** `.caret_color(c)`, `.selection_color(c)` and
  `.caret_height(h)` set them; unsaid, they're the system's colours and the caret is as tall as its line.
- **A field takes every Backspace.** `.pass_backspace_at_start()` leaves one that finds nothing to
  delete to the app's `on_key("backspace")`, for a search field whose token leaves on Backspace.
- **A field can take over an editing command with `.edit_command(f)`.** `f` gets the text, the
  selection and AppKit's command name (`"insertNewline:"`, `"insertTab:"`, `"insertBacktab:"`), and
  returns a `TextEdit` to apply as one undo step or `None` to let the field handle it.
- **An editor draws list lines as lists with `.line_style(f)`.** `f` gets a line and returns a
  `LineStyle` with its hanging indent, the width of its leading spaces and a character to draw for
  its marker, while the text keeps its own.
- **Type-to-select is `on_any_key`.** It gets what `on_key` chords didn't take. `e.text`
  is empty for keys that type nothing (arrows, enter, escape), and `e.mods` still has
  cmd and ctrl, so skip those yourself.
- **Scroll bars are opt-in.** Write `.indicators()` on each scroll container that should have them. They're
  overlay bars: they appear while scrolling, fade, thicken under the pointer and drag. A container
  that has them takes presses in its right 17 pt.
- **Scrolling doesn't re-render.** `cx.scroll("key")` reads where a container is now. A
  view whose nodes depend on the offset (a hand-virtualized grid, a sticky band) uses
  `.on_scroll(..)` on the container: it runs once per frame the offset changed, before that
  frame renders, so the re-render lands in the same frame.
- **Curves and outlines in a canvas.** `polyline` and `polygon` are straight lines. For beziers, arcs,
  dashes, round joins or a fill with holes, build a `Path` and `c.fill(&path, ..)` or
  `c.stroke(&path, ..)`. A `Path` is a plain value: keep one in your view and `clear()` it rather than
  building a new one each frame if the shape is big.
- **Pixels you change.** Don't make a new `Pixels` for every edit: `pixels.update(x, y, w, h, bgra)` writes the
  changed rect into the texture it already has, and windows showing it draw the change. Colours from a wide-gamut renderer go in `Pixels::p3`.
- **Panning and zooming your own canvas.** A scroll container moves its content for you. To
  pan or zoom something yourself (an image viewer, a map), put `on_wheel` on it: it gets every
  wheel and trackpad scroll over it, raw, with `e.precise`, `e.phase` and `e.momentum`, and
  nothing beneath it scrolls.
- **Sizing one thing by another's laid-out size.** `cx.rect("key")` reads where a keyed node of
  the view's own render landed last frame and re-renders the view when that changes, so a fold can
  open to its body's height: key the body, read `cx.rect("body").map_or(0.0, |r| r.h)`, and draw it
  at its own height inside a clip of the height you want. It's a frame behind the layout it reads.
- **Two bands that scroll as one.** Give two `scroll_x` containers the same key and they
  share one scroller: a swipe over either moves both, with no re-render. Don't put the rows
  and the header in one container when something has to paint between them.
- **Dragging onto targets.** `on_drag` is the source and `on_drag_over` and `on_drop` the
  targets. Keep what's being dragged in your view. A ghost drawn under the pointer takes the
  hit unless it's `.passthrough()`. `on_drag` fires `Began` at the press, and `cx.dragging()`
  is true from there, so measure your own threshold from `cx.pressed_at()`. A press that
  travelled 2 points doesn't click, and targets hear about it from there. With
  `cx.dragging()` true and `cx.pressed_at()` none, the drag came from outside.
- **Raising a dragged row over the others.** Among siblings in the same layer the later ones draw
  on top and take the hit, so add the lifted row last, keyed and `.absolute()`. `.above_native()` is no substitute: it changes the layer a node draws in, not
  which one takes the hit. Moving a keyed node among its siblings doesn't end its drag. [Recipe 41](recipes.md#41-a-list-reordered-by-dragging)
  is a whole reorderable list.
- **Handing a drag to the system.** When an `on_drag` leaves your content, call
  `beginDraggingSessionWithItems:event:source:` with `cx.current_event()`, then
  `cx.cancel_drag()`. AppKit doesn't retain the source, so keep it alive. It lands through
  `on_drop` like any drag from outside, in any window.
- **A spring-loaded target.** `on_drag_over` only fires when something happens, and a drag
  can rest with no events. Call `cx.next_frame(&cx.entity())` from render while
  `cx.dragging()` to run per-frame timing: the display link keeps ticking under a drag.
- **A control library.** A handler's `this` is the view that rendered the node, which a
  library hosted under many views can't name. `|_: &mut AnyView, e, cx| ..` runs under any
  of them; reach the app through `cx` and what the closure captured.
- **Columns of numbers.** SF Pro's digits differ in width. `.font(Font::TABULAR)` makes them
  one width, with the same weights and size, so sizes and dates line up. Another font gets the same
  with `.font(Font::family("Avenir Next").tabular())`.
- **Measuring text in a row.** Item builders have no `Cx`, so `coffee::text_width` and
  `coffee::text_size` don't take one. They match what a text node with the same style
  measures, to the device pixel.
- **Reaching the app from outside a handler.** An AppKit callback calls
  `coffee::on_main(|cx| ..)`. Your own thread calls `coffee::post(|cx| ..)`, which needs a
  `Send` closure. Both defer if the `Cx` is in use, so neither can re-enter a handler.
- **Global caches.** Coffee can't see an icon cache change. When one does, call
  `cx.refresh_windows()`; calling it for every thumbnail that lands in a frame is fine.
- **Scroll position when a view is hidden.** A keyed scroll container keeps its
  offset while it's out of the tree, so a list you hide behind a detail view comes
  back where it was. You don't need to save it.
- **`button` has no chrome.** It's a box with a hover tint. Style it yourself
  (padding, background, rounded corners), or use `native::switch` / `native::slider`
  for system controls. Its built-in hover and pressed backgrounds replace your
  `.bg(..)` while they apply, so a colored button needs its own
  `.hover(|n| n.bg(..))`. A later `.hover` replaces an earlier one.
- **A system control, not a look-alike.** `native::switch`, `native::slider`, `native::segmented`,
  `native::checkbox`, `native::radio`, `native::popup`, `native::popup_items`, `native::field`, `native::stepping_field`,
  `native::search_field`, `native::large_search_field`, `native::progress`, `native::stepper`, `native::secure_field`, `native::date_picker`,
  `native::color_well`, `native::spinner`, `native::button` and `native::default_button` are AppKit on a Mac
  and UIKit on a phone. `.enabled(bool)` greys a native push, default, checkbox or radio button,
  switch, slider, pop-up or text field out as the system does and stops it taking input while false;
  on any other node it does nothing. `.in_row()` gives a native switch, pop-up or text field the
  look it has in a System Settings row (a mini switch, a pop-up as wide as its chosen row that
  shows its border under the pointer, a plain right-aligned field) and does nothing on any other
  node, or on iOS. A text field in a row also sends its text as it is typed, and again on Return
  or leaving it. A password goes in `native::secure_field`, which never puts it in the accessibility tree;
  a day in `native::date_picker` as `"YYYY-MM-DD"` in `e.text`; a colour in `native::color_well`, whose
  `e.text` is `#rrggbb` or `#rrggbbaa`. `Color::parse_hex` and `.to_hex()` convert those strings, so a
  stored `Color` goes in and comes back out. `native::progress` shows a number from state and takes no touches.
  `native::tab_bar` is the system's own tab bar: give it the full width at the bottom of the window and the
  system draws its capsule and handles taps and scrubbing, with `e.value` and `e.text` the tab
  chosen. Draw nothing of Coffee's over it: a node over a tab for its `ax_id` needs `.passthrough()` and no
  `.on_click`, `.bg` or border, or else it takes the touch and the bar never gets it. `coffee tabbar` reads the bar back:
  its capsule, the chosen tab, and `covered=no` when nothing of Coffee's lies over it.
- **A toolbar is AppKit's, or a `UIToolbar`.** `cx.toolbar(id, Toolbar::new()..)` after opening the window gives
  it real NSToolbar buttons, drawn and laid out by the system, so they match the system. On a phone it is
  a `UIToolbar` under the safe area, and an empty `Toolbar::new()` takes it away. `coffee toolbar` lists its
  items with frames and `coffee toolbar ID` presses one, so both platforms can be driven with nothing on screen.
  An item's on state and symbol are read from your state after each turn: don't rebuild the
  toolbar to change them. For a page with other items, call `cx.toolbar` again: the items in both lists stay
  on screen as they are, and a search field keeps its text and the keyboard. A button that opens a menu or
  popover should `.opens_on_press()`.
- **Light and dark.** Coffee's colours are plain sRGB, so a view that should follow the system
  picks them from `cx.is_dark()` in render; it re-renders when the appearance flips. Check both
  with `coffee appearance dark` and `coffee appearance light`, then `coffee appearance system`.
- **Checkmarks, greyed-out items, changing titles.** Don't rebuild the menu bar when state changes. Put
  `.checked(&entity, |this: &V| ..)` (or `.mark(..)` with `Mark::Mixed` for a dash), `.enabled(..)`, `.title(&entity, |this: &V| String)` ("Undo Move",
  "Hide Rulers") or `.visible(..)` after the item: AppKit asks as the menu opens, and a disabled item's
  shortcut does nothing. `.icon("symbol")`, `.alternate()`, `.indent(n)` and `.id("name")` (read in the
  handler as `e.text`) go the same way; the reference lists them. A control that lives in a menu (a
  slider, a row that toggles without closing it) is an `NSView` of yours in `.view(..)`.
- **A pop-up button is a button and `cx.pop_up_menu`.** Key the button, and on click pass the menu, the
  button's `cx.anchor("key")` and the selected row: the menu opens over the button as an `NSPopUpButton`'s
  does. `cx.anchor` is where the node is painted, scroll applied, from any handler; `cx.rect` is for a
  render sizing by what laid out, and only knows a key once a render has asked for it.
- **Bare-letter shortcuts.** A menu row with the chord `"r"` runs on that key, and doesn't take a letter
  typed into a focused Coffee `input`. Tool menus can use them; `coffee key r` follows the same rule.
- **Shipping more than a binary.** `coffee build --release` reads `[package.metadata.coffee]`:
  `info-plist = "bundle/Info.plist"` for document types, URL schemes and `NSAccentColorName` (any plist
  format; its keys replace the generated ones), `icon` (an `.icns`), `assets` (an `.xcassets` folder or an
  Icon Composer `.icon`, compiled by `actool`), `resources`, `frameworks` (bundled, linked and signed) and `link-frameworks` / `link-libraries`.
  A typo in a key or a path stops the build before the compile. See [the keys](reference.md#bundling).
- **Tests drive the app in process.** A test binary with `harness = false` calls `coffee::run_test(setup,
  scenario)`: windows open hidden, nothing takes focus, and `cx.driver(window)` clicks, types, drags (whole, or `mouse_down`, `mouse_move` and `mouse_up` apart, to read or press a key between),
  scrolls, pinches and reads the tree, pixels and accessibility tree, each action finished (frames and
  callbacks included) before it returns. A hidden window has no display link, so `coffee perf --frames N`
  and `driver.perf(n, ..)` draw their frames one after another; `--wheel KEY` and `--pinch KEY` drive nodes
  with `on_wheel` and `on_pinch`. No hidden window is key, so a test that depends on where the keyboard goes calls `cx.activate_window(id)` (it only makes the window key, nothing comes on screen) and sends its keys with `d.keyboard().key(..)`, which drives `cx.key_window()` as a real key press reaches it.
- **A menu bar item is a `StatusItem`.**
  - `cx.status_menu(StatusItem::new().square().symbol("bookmark", "Shelf"), menu)` opens a native menu on
    click. Its rows are the same `Menu` as the menu bar's, so `.checked(..)`, `.enabled(..)`, `.title(..)` and
    `.visible(..)` follow app state as it opens; call `cx.set_status_item_menu(id, menu)` only when the rows change.
  - `cx.status_item(spec, |cx, id| view)` opens a panel holding that Coffee view instead.
    `cx.open_status_item_popover(id)` and `cx.close_status_item_popover(id)` drive it, and
    `cx.on_status_item_popover(id, &entity, |this, open, cx| ..)` runs as it opens and closes.
    `.system_menu()` on the spec makes the panel one of the system's own menus: glass, right under the menu
    bar, as tall as its `.self_start()` root, its view made once and kept while closed.
  - Shape it with `.square()` or `.width(24)`; fill it with `.symbol(name, label)`, `.symbol_value(0.4)`,
    `.symbol_size(14, 500)` or `.icon_png(..)`. `.autosave_name("Shelf.Main")` keeps the place the user dragged it to.
  - Change it with `cx.set_status_item_title`, `cx.set_status_item_tooltip` or `cx.set_status_item(id, spec)`, and
    take it away with `cx.remove_status_item(id)`. In a test run nothing goes on the real menu bar. See
    [Menu bar items](reference.md#menu-bar-items).
- **A popover is a view of its own.** `cx.popover(Popover::new(cx.anchor("key").unwrap(), Edge::Bottom), view)` shows
  a view in a real `NSPopover`; give it its own entity, since closing the popover releases the view like closing a
  window. It reads the state it edits from an entity of yours. Size its root (`.w(252)`, or `.self_start()` for
  its content's height) and the popover follows; bind `on_key("escape")` to `cx.close_popover(id)`. One opened from a `.system_menu()` panel
  is part of the menu: its clicks leave the menu open, keys its focused node or field takes don't reach the panel,
  and it closes as the menu does, by Escape too. Drive it with
  `coffee windows` for its number, then `coffee --window N tree`, `click`, `type`, `shot`; none of it needs the
  window on screen.
- **Custom controls say what they are.** A box with an `on_click` is a button to VoiceOver, and
  that is all Coffee can know. A checkbox, a radio, a slider, an outline row says so:
  `.ax(Role::Checkbox).ax_value(1)`, `.ax_id("snap")` so tests find it, `.ax_level(2).ax_selected(true)`
  on outline rows. To change selection on the Mac, add `on_ax_select` (1 selects, 0 deselects).
  Use `.on_ax_action("Open", ..)` for an operation that would otherwise need a double-click.
  A slider you draw takes `.on_adjust(..)`, which VoiceOver calls with `e.value` 1 to
  raise it a step and -1 to lower it, since a drag is no use to it. Elements nest in the nearest ancestor that is one, so give a container
  `.ax(Role::Outline)` or `.ax(Role::Group)` and its rows nest under it. A native control already says what it is: give it a `.label(..)`
  when nothing on it names it (`native::small_switch(on).label("Launch at login")`), and an `.ax_value("25 percent")` only to
  speak its value in words. VoiceOver reads a `.tooltip(..)` as help, opens an `on_right_click` menu from anything drawn in the
  node, and takes `text("Library").ax(Role::Other("AXHeading"))` as a heading named by its text. `coffee a11y --local` prints
  the tree to check, and `coffee a11y press ID` presses an element as VoiceOver does.
- **Rows of your own in a menu.** A `Menu::view` row takes its own clicks: drive them with
  `coffee menu click N X Y` (points into the row's view), after `coffee menu open N` for one in a
  submenu (`coffee menu click 3>0 X Y`).
- **Context menus over ssh.** A menu opened in an app launched over ssh may close by
  itself because the app isn't frontmost. Drive it fast with `coffee rightclick X Y`,
  then `coffee menu` (list) and `coffee menu N` (pick).
  `coffee menu 3>1` picks item 1 of item 3's submenu (`3>1>0` one level deeper): each level is entered as opening it would, so a disabled
  parent refuses and a submenu made by `rows_from` is made first.
- **Every `coffee` command draws any pending frame first,** so `tree` and `shot` show
  the result of the command before them, and back-to-back `type` / `key enter` calls
  see each other's effects.
- **`coffee tree` lists a `list`'s or `masonry`'s built count, not its items.** To check
  what's inside one, use `coffee hit X Y` on a row, or a `coffee shot`.
- **Drags can be driven.** `coffee drag X1 Y1 X2 Y2` presses, moves and lets go, with `on_drag`,
  `on_drag_over` and `on_drop` firing as for a hand on the mouse; `--hold MS` rests at the end
  first, for a spring-loaded target or to let go without a fling. Starting on a hosted view, it's
  real AppKit events that the view tracks.
- **Native controls and the menu bar can be driven.** `coffee click` on a hosted view, or
  on a view of the app's over Coffee elsewhere in the window (its frame view, titlebar or
  toolbar), is a real click that AppKit tracks: a `native::switch` toggles and a slider
  jumps to the clicked spot. While a hosted control has first responder, `coffee key` and `coffee type`
  send it real key presses. `coffee natives` shows what AppKit has: stacking, frames,
  retain counts, the key loop. `coffee set KEY VALUE` sets an exact value on either platform, and gives a
  field a string, a date picker `2027-05-14` or a colour well `#ff5500` as the rest of the line.
  `coffee toolbar` lists the window's toolbar items with frames and `coffee toolbar ID` presses one; a
  finger's `coffee tap` at a `cx.toolbar_item_frame(..)` point presses it too, and on iOS
  `coffee longpress X Y` holds 400 ms or more to fire the node's `on_right_click`. `coffee tabbar`
  reads a hosted `native::tab_bar` back from the system: its capsule, the tab chosen, and `covered=no` when nothing of Coffee's lies over it. `coffee key CHORD` tries menu bar shortcuts first, like a real
  key press, and into a focused input takes the keyboard's route through the system's key bindings
  ([details](reference.md#the-coffee-cli)). `coffee menubar View` lists a menu with its checks, and `coffee menubar "View >
  Sort By" 1` picks an item, shortcut or not.
- **Hosting your own AppKit views.** Get the view from `native::keyed(key, make)` and show
  it with `native::view(ptr)`, in `render` or `.item(..)`. Key a list row's views by what the
  row shows, not its index. Compare what you write to a view with what you last wrote rather
  than reading it back, since AppKit normalizes values. Read a control's value in its action,
  then call `native::send(view, value, text)`, which reaches `.on_change`. An overlay over
  them, or a drag ghost, needs `.passthrough()`, and `.opaque()` is what blocks the pointer
  (not the wheel) on an area with no handlers.
- **Clearing or replacing an input's text:** set the string it was built from
  (`this.query.clear()`). The field picks it up on the next render.
- **`cx.focus("key")` selects the field's whole text,** every time, like tabbing into
  an NSTextField. `coffee type --into KEY TEXT` focuses first, so it replaces the
  text. On any other node it selects nothing: the node just takes the keys.
- **`cx.focus`, `cx.scroll_to`, `cx.scroll_offset` and `cx.window_size` mean
  `cx.this_window()`:** the window whose render or handler is running. A view's own
  timer or spawn callback runs in that view's window, even if another window is key. A
  callback on a data entity that no window shows runs in the key window.
- **Copy several things at once with `coffee::pasteboard`.** `pasteboard::general().set(&[Item::Text(..),
  Item::Data("com.example.layers", &bytes), Item::Png(&png)])` puts a selection on the clipboard as text,
  as your own format and as an image, and a paste takes the richest one it knows with `data("..")`.
  Test with `pasteboard::named("com.example.test")` or `unique()`, never the clipboard: they are
  separate, and `coffee pasteboard com.example.test` shows what's on one.
- **HTTP is `coffee::http`, not a blocking call.** `Request::get(..).header(..).timeout(..).send(cx,
  |result, cx| ..)` calls back on the main thread with a `Response` for every HTTP status (404
  included); `Err` means no response arrived. Store the `Task` it returns: dropping it cancels the
  request, so use `.detach()` to let it finish unwatched. `Request::post(url, body)` sends a body, and
  `.download(path, cx, progress, done)` streams to a path that must not exist yet, reports progress
  at most once per 100 ms, and leaves no file if it fails or is cancelled.
- **Streaming connections are `coffee::websocket`.** `Connect::new("wss://…").header(..).open(cx,
  |event, cx| ..)` calls back on the main thread with `Event::Open`, `Text`, `Binary`, and one last
  `Closed { code, reason }` or `Failed(failure)` (`failure.http_status` is `Some(401)` when the
  upgrade got an ordinary HTTP answer). Use `socket.send_text(..)`, `send_binary(..)` and `close(code,
  reason)`; dropping the `Socket` sends close code 1001 and stops events.
- **Bound network responses with `Request::max_bytes(n)`;** `.same_origin()` refuses cross-origin redirects, and all requests strip Authorization across scheme, host or port changes.
- **JSON is `coffee::json::Value`:** `Value::parse(text)` reads strict JSON; `get`, `as_str`, `as_f64`, `as_bool`, `as_array` inspect it and `to_string()` writes compact JSON.
- **Secrets go in `coffee::keychain`, never a plain file.** `keychain::set(service, account, &bytes)`
  stores a generic password in the user's login keychain and `keychain::get(service, account)` reads
  it back (`Ok(None)` if it isn't there); `keychain::delete(service, account)` removes it. The
  service and account are the whole address (no access group). Never log the value. Keychain calls
  touch the user's real keychain, so test with a service name of your own.
- **Hashes, sealed boxes and signatures are `coffee::crypto`.** `coffee::crypto::sha256(bytes)`
  hashes bytes and `coffee::crypto::sha256_file(path)` streams a file through SHA-256 without
  loading it whole; `coffee::crypto::open_aes256_gcm(&key, &sealed)` opens a 12-byte nonce,
  ciphertext and 16-byte tag with AES-256-GCM and no additional data (`None` if the tag or length
  is wrong); `coffee::crypto::verify_ed25519(&public_key, message, &signature)` checks a 64-byte
  Ed25519 signature against a raw 32-byte public key.
- **A cursor of your own is `Cursor::image`.** Make it once, in setup or a handler, from `Pixels` (a tool's
  crosshair, a brush outline) and keep the `Cursor` it returns: `.cursor(self.brush)`. The diagonal
  resize cursors are `ResizeNwse` and `ResizeNesw`. `coffee move X Y`, then `coffee cursor`, shows what
  AppKit has set.
- **Asking the user is a sheet, never a loop.** `cx.alert(Alert::new(..).button("Save").button("Cancel"),
  &cx.entity(), |this: &mut Doc, e, cx| ..)` and `OpenPanel`/`SavePanel` with `.sheet()` attach to
  `this_window` and call back with the answer (`e.button`, `e.suppressed`, `e.paths`) while the app
  goes on drawing. Don't use `runModal` for these. A save panel's callback isn't called on cancel; an
  alert's always is, since every answer is a button. A question about the whole app, such as quitting
  with several documents unsaved, is `Alert::new(..).modal()`: over every window, no window needed.
- **A document that can be unsaved is `set_document`, `on_should_close` and `on_should_quit`.**
  `cx.set_document(id, Some(&path), edited)` puts the file's icon in the title bar and the dot in
  the close button. `on_should_close` answers AppKit's "may this window close?", and `false` keeps
  it: ask the user (a sheet, `cx.alert`), then `cx.close_window(id)`, which closes without asking.
  `on_should_quit` is the same for the whole app and may answer `Quit::Later` while the sheet is
  up, then `cx.reply_to_quit(true or false)`; the app keeps running, drawing and handling
  messages meanwhile. `coffee close` and `coffee quit` drive both from the terminal, and
  `coffee windows` shows the file and the dot.
- **Signed app updates use `instant-coffee-update`.** Bracket critical work with `set_busy`, and call `healthy` only after state restoration and a working first frame. [ship.md](ship.md#in-app-updates) is the guide; [recipe 40](recipes.md#40-signed-updates-with-first-frame-state) shows the setup.
- **Quit through `cx.quit()`,** not process exit: it honors the app's quit veto and runs its quit handlers.
  `cx.quit_if(|cx| still_idle)` asks the closure again just before quitting; false leaves the app running,
  so retry on the next real state change. A quit by the user never asks it.
- **Closing a window from its own handler is fine.** It finishes when the handler
  returns, so the rest of the handler still sees the window and `this`.
- **Closing the last window quits the app,** unless setup called
  `cx.stay_open_without_windows()`. Then answer `cx.on_reopen` by opening a window, or a
  click on the Dock icon does nothing.
- **Opening at login and the Dock icon can change under you, or under the user.** The user turns
  login items on and off in System Settings, so `cx.login_item()` asks the system every time and
  Coffee keeps no copy: read it when your settings open and again in `cx.on_activate`, keep what you
  read in the view, and after `cx.set_login_item(on)` show the answer, `NeedsApproval` included. An
  app that lives without a Dock icon puts `LSUIElement` in its `info-plist`, calls
  `cx.stay_open_without_windows()`, opens no window when `cx.opened_at_login()` (read in
  `on_launched`), and calls `cx.set_dock_icon(true)` as it opens a window and `false` from
  `on_window_closed`. Such an app does not take focus at launch unless it opens a window.
- **A run that must show nothing is `coffee::accessory()`.** `.hidden().activate(false)` keeps a
  window off screen and the app behind the frontmost one, but the app still gets a Dock icon and an
  app-switcher entry. `coffee::accessory()`, called before `run`, drops those (and the menu bar):
  `coffee::app!(before: || coffee::accessory(), |cx| ..)`.
- **`.activate(false)` opens a window without taking key,** for a panel beside a document.
  `.hidden()` doesn't show it at all: call `cx.draw_now(id)` before showing it from the
  same handler, or before beginning a sheet with it, so AppKit doesn't animate an empty
  window.
- **For what Coffee doesn't wrap, there's `cx.ns_window(id)` and `cx.ns_view(id)`:**
  plain pointers, good while the window is open. Don't start a modal loop (`runModal`, a
  menu's `popUp`) from a handler or `cx.after`: Coffee can't draw or handle anything until
  it ends. Use `coffee::run_loop_soon(|| ..)`.
- **To blur, scale, turn, tilt or nudge a whole group, put the effect on the group.** `.content_blur(4)`,
  `.scale(0.4)`, `.rotate(-135.0)`, `.tilt_x(90.0)` and `.offset(0, 6)` take the node and everything in it as one
  picture and leave layout alone, so nothing around it moves; changing `w` and `h` instead reflows the row.
  `.backdrop_blur` is the other one: it blurs what's behind. Finish on the resting value (0, or a scale of 1):
  at 0.99 the node still holds a texture. Hosted native controls only follow `.offset`. [Recipe 42](recipes.md#42-a-card-and-a-seal-that-come-out-of-a-blur) uses them.
- **Lists keep their scroll offset when their contents change.** After a filter
  shrinks one, call `cx.scroll_to("key", pt(0.0, 0.0), false)` if it should go back to
  the top.
- **Track selection by a stable id, not a row index,** when rows can be inserted or
  deleted. Otherwise every insert or delete has to fix up the index.
- **`rgb` takes six hex digits** (`rgb(0x0a84ff)`) and panics on eight. Use
  `rgba(0x0a84ff55)` for alpha.
- **To brighten a system material, add light: `rgba(0xffffff33).plus_lighter()`.** White at an
  alpha covers what's behind it and greys it; this keeps it and adds to it. It's a color, so it works in `.bg`, `.color` and `.hover`.
- **Panics exit the app with code 101** and print the message. Read stderr, or the
  `coffee dev` output.
- **A finger has no hover and a phone has no menu bar.** Anything that only appears on
  hover never appears for a finger (an iPad's trackpad does hover), `.tooltip(..)` and
  `.cursor(..)` do nothing, and a `Menu` row is reached through a long press
  (`cx.context_menu`), a `native::popup` or a button, not a bar. Unsaid, the platform handles
  it: a long press already opens the context menu, and `cmd-[` already arrives from a
  left-edge swipe.
- **A phone's edges are not padding you can hard-code.** The island, the home indicator
  and the keyboard are `cx.safe_area()` and `cx.keyboard_inset()`; a screen padded with
  fixed numbers is clipped on one phone and floating on another. `coffee ios shot` shows
  the composite, island and keyboard included, which is how you check it.

## Errors

Compile and runtime errors name their fix. The common ones:

| you wrote | the error | the fix |
|---|---|---|
| a `render` whose last line ends in `;` | `E0308` mismatched types: expected `Node`, found `()` | remove the semicolon |
| `col().children(names.iter())` | `String` can't be a child | map it: `.children(names.iter().map(\|n\| text(n)))` |
| `cx.window(.., cx.new(Settings))` without `impl View` | `Settings` isn't a view | `impl View for Settings { fn render(&mut self, cx: &mut Cx) -> Node { col() } }` |
| a closure typed `this: &mut Settings` on a node `Sidebar` rendered | panic: a handler on this node expects `Settings`, but `Sidebar` rendered it | write `this: &mut Sidebar`, or move the node |
| `input(&self.query)` with no key | warning: it has no key, so its caret and selection reset every render | `.key("search")` |
| `.on_key("esc", ..)` | panic naming the right chord | `"escape"` |

If an error doesn't tell you what to type, report it at <https://github.com/Cafekery/Coffee/issues>.
