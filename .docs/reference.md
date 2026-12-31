# Reference

Everything public in `use coffee::*`, the companion crates `coffee_update` and `coffee_settings`,
and the `coffee` command. Measurements are in points, and anything that takes `impl Points` accepts
any integer or float type. Concepts are in [guide.md](guide.md), working programs in
[recipes.md](recipes.md).

## Platforms

| | macOS | iOS | browser |
|---|---|---|---|
| views, nodes, styles, events | yes | yes | yes; of the [effects](#node-methods) only `offset` draws |
| `Cx` | yes | yes | entities, windows' own state, focus, scrolling, timers and `channel()`; not `spawn`, `open_url`, `haptic`, `share`, `quit`, `on_quit` or anything in the next two rows |
| `native::`, menus, panels, toolbars, popovers, `pasteboard` | yes | yes, as the platform has them; see [The same app on a phone](#the-same-app-on-a-phone) | no |
| `http`, `keychain`, `crypto`, `websocket` | yes | no | no |
| hot updates, `coffee_update`, `coffee_settings` | yes | no | no |
| `coffee dev`, the inspector commands | yes | `coffee ios` | no |

In a browser one Wasm instance draws one window into one WebGL2 canvas, and one point is one CSS
pixel. `mount(canvas, url)` from `coffee.js` starts it and `app.destroy()` ends it; see
[web.md](web.md).

## Cargo features

Cargo features of the `instant-coffee` package, all off by default:

| feature | adds |
|---|---|
| `gpu-textures` | more [`Pixels` methods](#images), for an app that shows thousands of pictures of its own at once, such as a wall of thumbnails |
| `private-symbols` | lets `symbol(..)` draw the SF Symbols reserved for the system. Not for an app that goes through the App Store |
| `preheat` | `.on_preload(..)` and `cx.preloaded(key)`; see [Events](#events) |

`instant-coffee = { version = "0.1", features = ["gpu-textures"] }` turns one on.

## App and windows

On iOS, instead of starting an app, `unsafe { coffee::ios::embed(host, setup) }` fills a live
`UIView *` (`*mut std::ffi::c_void`) with the one window `setup: impl FnOnce(&mut Cx) + 'static`
opens. `coffee::ios::detach(host)` closes it. Call both on the main thread. While
[embedded](ios.md#embed-in-uikit), `cx.ui_view(id)` gives the child, `cx.ui_window(id)` and
`cx.ns_window(id)` return null.

```rust
coffee::app!(|cx: &mut Cx| {                       // the entry point; also what `coffee dev` hot-reloads
    let root = cx.new(MyApp::default());
    cx.window(Window::new("My App").size(1100, 720), root);
});
```

`coffee::app!(before: || { .. }, |cx: &mut Cx| { .. })` runs `before` first thing in
`main`, before AppKit starts up, so a thread it starts
loads what the first frame shows meanwhile: results it sends through a `channel()`, or
that a `cx.spawn` in setup is waiting on, are in the first frame if they're done when
setup returns. `coffee dev` runs it again on every restart.

`coffee::run(|cx| ..) -> !` is the same without the macro, for apps that need their
own `fn main()`. Those apps can't use `coffee dev`.

Open as many windows as you like, in setup or from any handler. Each has its own
layout, frames, input, focus and keyed state. Closing the last one quits the app,
unless you've called `cx.stay_open_without_windows()`.

**`Window`**, built with chained methods:

| method | effect |
|---|---|
| `Window::new(title)` | 800×600, centered, titled |
| `.size(w, h)` | initial content size |
| `.min_size(w, h)` | the smallest the user can resize it to |
| `.position(x, y)` | top-left corner, measured from the main screen's top-left (default is centered) |
| `.transparent_titlebar()` | content runs under the titlebar, and the traffic lights float over it |
| `.traffic_lights(x, y)` | where the close button's top-left sits; they stay there when the title or the document mark changes |
| `.vibrancy(Material::Sidebar)` | translucent window; paint panels with alpha (`rgba(0x1e1e21b8)`) so the frost shows |
| `.activate(true)` | at launch, takes the front even from another app the user is in, such as the terminal that launched it; unsaid, the app comes forward unless the user is busy elsewhere |
| `.activate(false)` | opens in front of the app's windows without taking key, for a panel beside a document; at launch, leaves the app behind the frontmost one |
| `.panel()` | an NSPanel rather than an NSWindow; it hides while the app is in the background |
| `.floating()` | stays above normal windows; with `.panel()`, a utility window |
| `.borderless()` | a panel with no chrome: transparent, no shadow, not movable, takes no file drops, and clicking it doesn't activate the app; opens in front without taking key |
| `.transparent()` | a clear window and Metal layer with no material of its own, for a backdrop you put behind `cx.ns_view(id)` |
| `.wide_gamut()` | draws in a wide-gamut layer (float16, tagged extended sRGB) so `Pixels::p3` shows colours outside sRGB as they are on a Display-P3 screen; sRGB content is exactly what it was. It takes twice the memory per frame buffer, and `coffee shot` of it is still sRGB. Off by default |
| `.tabbing("docs")` | lets it join AppKit's window tabs with the other windows of that identifier; without it a window never merges into a tab, even under "Prefer tabs: Always" |
| `.tab_bar(false)` | the window joins tab groups and switches tabs as any, but AppKit's tab bar never gets into its titlebar; the app's own list is the tab UI. Default true; not with `.ns_class(..)` |
| `.resizable(false)`, `.minimizable(false)`, `.closable(false)` | removes that ability (all default to true); `.closable(false)` leaves the close button disabled and Cmd-W does nothing, while `cx.close_window` still closes it |
| `.own_keys()` | keys without ⌘ go to this window's own views only, never to the menu bar's rows bound to them (Return, Escape, a letter): a dialog's default and cancel keys; its ⌘ keys still reach the menu bar |
| `.own_key("z")` | that one key goes to this window's own views only, never to the menu bar's row bound to it, with or without ⌘ (`"cmd-p"`); the row stays enabled and shows its key (a key held for a tool whose release the views must see, a bar that binds a ⌘ key the menu bar has too) |
| `.show_after_launch()` | opened during launch, comes on screen once AppKit has finished launching, its first frame already drawn, so it gets AppKit's open animation (the default shows it during launch, sooner, without one) |
| `.hidden()` | opens without coming on screen, but still draws. Show it with `cx.activate_window(id)`, or as a sheet of another window with `cx.begin_sheet(parent, id)` |
| `.will_resize(\|proposed: Size\| -> Size)` | asked about every size a live resize proposes (the frame size, titlebar included) and takes the answer: a minimum the window pulls against, sizes that snap. Runs inside AppKit's resize with no `Cx` |
| `.ns_class(class)` | opens as this NSWindow subclass, for an app adding methods of its own; setting a class over a window already open breaks AppKit's observers when it deallocates |

**`WindowId`** names a window: `Copy`, comparable, sorting in the order windows opened,
and harmless once the window has closed, when everything that takes one does nothing.

`Material` values: `Sidebar`, `HeaderView`, `Sheet`, `WindowBackground`, `Hud`,
`Popover`, `Menu`, `UnderWindow`.

On iOS a window is the app's one screen, made by the runtime's scene delegate: the title, `.size`,
`.position`, the title bar and traffic lights, `.vibrancy(..)`, tabs, panels and `.will_resize(..)` don't
apply, and `cx.window_frame(id)` reports the screen. Every other `Window` and `Cx` method means what it
says.

## Entities and views

| item | what it does |
|---|---|
| `cx.new(value) -> Entity<T>` | creates state Coffee owns; `Entity<T>` is `Copy`, `Eq` and `Hash` |
| `entity.read(cx) -> &T` | borrows it; a view that reads it while rendering re-renders when it changes |
| `entity.update(cx, \|t, cx\| ..) -> R` | changes it; views that read it re-render, except a view updating it from its own render, which has what it needs |
| `entity.update_if(cx, \|t, cx\| changed) -> bool` | `update` whose closure returns whether it changed anything; only then do readers (and the entity, if it's a view) re-render. For a parent's render handing a child view state that is usually the same: `wall.update_if(cx, \|w, _\| w.place(rect))` |
| `entity.is_alive(cx) -> bool` | true until it's released; `read` and `update` on a released entity panic, so check first if it might be gone |
| `trait View { fn render(&mut self, cx: &mut Cx) -> Node; }` | a view; render runs only when something it read changed |
| `view(&entity) -> Node` | embeds another view, which re-renders on its own; for the pointer it's the view's root node, so a root that's `.passthrough()` lets clicks and scrolls through to what's beneath |

## Nodes

These are free functions that each return a `Node`.

| function | builds |
|---|---|
| `row()`, `col()`, `stack()` | boxes: children laid out left to right, top to bottom, or stacked at the top-left |
| `spacer()` | an empty box that takes up the leftover space in a row or column |
| `button(node)` | a box with a subtle hover and no other chrome; add `.on_click` and style it yourself; its hover/pressed backgrounds replace your `.bg` while they apply, so colored buttons set their own `.hover(..)` |
| `text(value)` | any `impl Display`: `text("hi")`, `text(n)`, `text(format!(..))` |
| `rich(spans)` | text in several styles that wraps as one paragraph: `rich([span("Fixed in "), span("main").mono()])` |
| `span(value)` | one piece of `rich(..)`, any `impl Display`; chain `.color .size .font .mono .weight .bold .medium .italic .bg .rounded .underline .strikethrough .cursor` |
| `symbol("folder")` | an SF Symbol, sized with `.size(..)` and tinted with `.color(..)` |
| `image(src)` | an `IntoImage`: `&str` or `&Path` (a file, `~/` expanded), `&'static [u8]` (`include_bytes!`), or `&Pixels`; decoded in the background at the size it's drawn. A PDF (a `.pdf` file, or bytes starting `%PDF-`) is vector art: its first page is drawn by CoreGraphics at the size it's shown, so it's sharp at any size, and it lays out at its page's size in points |
| `input(&value)` | a single-line text field; needs `.key(..)` and `.on_change(..)` (new text in `e.text`) |
| `editor(&value)` | a multi-line text editor; same rules as `input` |
| `list(n)` | `n` rows, only the visible ones built: `.item_height(h)` for equal rows, or `.item_heights(\|this: &V, i\| h_i)` when rows differ, then `.item(\|this: &V, i\| node)`; needs `.key(..)` |
| `masonry(n)` | items in columns: `.column_width(w)`, then `.item_height(h)` (uniform grid) or `.item_aspect(\|this: &V, i\| w / h)` (masonry), then `.item(..)`; needs `.key(..)` |
| `canvas(\|c: &mut Canvas, bounds: Rect\| ..)` | you paint; give it a size or `.grow()`; the closure runs every frame it's painted, so capture data by value |
| `native::switch(on)` | the system switch; `.on_change` gets `e.value` (1.0 on, 0.0 off); `.enabled(false)` greys it out and stops changes while false |
| `native::small_switch(on)` | the system switch at the small control size, for a dense row or a menu; iOS has one size, so there it is the same as `native::switch`; `.enabled(false)` greys it out and stops changes while false |
| `native::slider(value, 0.0..=1.0)` | the system slider; `.on_change` gets `e.value`, with `e.phase == Phase::Ended` on release; `.enabled(false)` greys it out and stops changes while false |
| `native::stepped_slider(value, 0.0..=1.0, 0.25)` | the system slider that stops only at every `step` of its range, with a tick mark at each on macOS; iOS rounds the value and draws no marks. `.on_change` as for `native::slider` |
| `native::segmented(&[titles], selected)` | the system segmented control, segment `selected` on; `.on_change` gets `e.value` the index chosen. A title has no line break |
| `native::tab_bar(&[(title, symbol)], selected)` | the system's own tab bar (a real `UITabBar` on a phone, an `NSSegmentedControl` on a Mac): tab `selected` on, each tab a title and an SF Symbol (empty for a title alone). Give it the full width at the bottom, where the system insets its own capsule. `.on_change` gets `e.value` the tab chosen and `e.text` its title. A title has no tab and no line break. Draw nothing of yours over it: a node over a tab for its `ax_id` needs `.passthrough()` and no `.on_click`, `.bg` or border, or the bar never gets the finger. `coffee tabbar` says `covered=no` when nothing overlaps it |
| `native::spinner()` | the system spinning progress indicator, turning while it's painted; 20 pt square unless given a size |
| `native::search_field(text)` | the system search field showing `text`; `.on_change` gets `e.text` as it is typed, and again on Return. Like `native::field`, it never edits the app's value by itself |
| `native::large_search_field(text)` | the system search field at the large control size, drawn as on a sidebar's glass; iOS has one size, so there it is the same as `native::search_field`. `.on_change` as for `native::search_field`. On macOS, ↓ in it also calls `.on_change` with `e.value` -1 and `e.text` as it stands, so an app can move into its results |
| `native::glass(corner_radius)` | a translucent system material behind Coffee's drawing, its corners rounded by `corner_radius`. It takes no touches: give it a size, and draw what sits on it with `.above_native()` |
| `native::sidebar_glass()` | the system's sidebar material behind Coffee's drawing, edge to edge with square corners. It takes no touches: give it a size, and draw what sits on it with `.above_native()` |
| `native::checkbox(title, on)` | the system checkbox; `.on_change` gets `e.value` 1.0 checked, 0.0 not; the app sets `on`. After the user changes any native control the next frame shows the app's value again, so a value the app keeps (a rejected text, a refused row) is back on screen, not the user's |
| `native::radio(title, on)` | the system radio button; `.on_change` gets `e.value` 1.0 when chosen. A group is the app's: it sets each radio's `on` from one value |
| `native::button(title)` | the system push button; `.on_change` gets `e.value` 1.0 for each press; `.enabled(false)` greys it out and stops presses while false |
| `native::default_button(title)` | the window's default push button: the system draws it in the accent colour and Return presses it (`.on_change` as for `native::button`): with a native field focused AppKit does, with the keyboard anywhere else a Return that no `on_key` or field commit takes does (the driver's `key("enter")` too). One per window; it keeps Return when the window is begun as a sheet. `.enabled(bool)` greys it out and stops presses while false, Return included |
| `native::popup(&[titles], selected)` | the system pop-up button, row `selected` showing; `.on_change` gets `e.value` the index of the row chosen. A title has no line break. A `selected` past the last row shows none chosen. `.enabled(false)` greys it out and stops changes while false |
| `native::popup_items(&[Row(t) \| SymbolRow(symbol, t) \| Header(t) \| Separator], selected)` | a pop-up with disabled section headers, separator lines and system-symbol rows among its rows (`native::PopupItem`). `selected` and `e.value` count only the rows (`Row` and `SymbolRow`), from 0, and `coffee set KEY N` addresses them the same way. A `selected` past the last row shows none chosen. |
| `native::field(text)` | the system text field showing `text`; `.on_change` gets `e.text` when the user commits (Return, or leaving the field). It never edits the app's value by itself: the app parses the text, formats the number it keeps, and sets it back. `.enabled(false)` greys it out and stops it taking input while false |
| `native::stepping_field(text)` | the same field, and ↑ / ↓ in it also call `.on_change` with `e.value` +1 / −1 (±10 with ⇧) and `e.text` the text as it stands, uncommitted; the app steps its own number. `type --into KEY` and `key` reach it in a window that isn't shown |
| `native::progress(value)` | the system determinate progress bar, `value` clamped to `0.0..=1.0`: an `NSProgressIndicator` bar on a Mac, a `UIProgressView` on a phone. It takes no touches, so it needs no key |
| `native::stepper(value, 0.0..=10.0, 1.0)` | the system numeric stepper (`NSStepper` / `UIStepper`) showing `value`; `.on_change` gets `e.value`, the value it stepped to, inside the range |
| `native::secure_field(text)` | the system password field showing `text` (`NSSecureTextField` / a `UITextField` with `isSecureTextEntry`); `.on_change` gets `e.text` with every keystroke, paste included, and again when the user commits it, and the text is never in the accessibility tree |
| `native::date_picker("2027-05-14")` | the system compact calendar picker on that day, read and written as `"YYYY-MM-DD"` in UTC (`NSDatePicker` / a `UIDatePicker` in UTC Gregorian); `.on_change` gets `e.text` the day picked, `"YYYY-MM-DD"` |
| `native::color_well(color)` | the system colour well showing `color` (`NSColorWell` / `UIColorWell`); `.on_change` gets `e.text` the colour picked, `#rrggbb` or `#rrggbbaa` as `Color::to_hex` writes it |
| `unsafe { native::view(nsview_ptr) }` | any `NSView *` (a `UIView *` on iOS), placed by layout and cut where Coffee's drawing is cut, over Coffee's content, or with `.below()` under it; it moves on the same frame as what's around it, because a window presents in the Core Animation transaction on every frame that moves or changes a hosted view |
| `native::keyed(key, \|\| make) -> *mut c_void` | the view hosted under `key` in the window being built, for `native::view`; works in `render` and `.item(..)`. See "Hosted AppKit views" |

Children: `.child(node)` takes a `Node` or an `Option<Node>`, where `None` adds
nothing (`IntoChild`). `.children(iter)` takes any iterator of nodes.

## Node methods

All of these chain on any node and return `Node`.

**Structure and identity**

| method | effect |
|---|---|
| `.key(k)` | stable identity across renders, needed on inputs, lists, scroll containers, and animated nodes; must be unique in the window, and another window can use the same one for its own scroller, field and focus. The exception is scroll containers: ones sharing a key share one scroller and move in lockstep with no re-render, for two bands with something drawn between them; the first painted each frame sets its sizes, and each stays its own node for input |
| `.tooltip(text)` | the system tooltip when the pointer rests on the node, and on a Mac the help VoiceOver reads for it |
| `.when(cond, \|n\| ..)` | applies the closure only when `cond` is true |
| `.label(s)` | what VoiceOver says, needed on icon-only buttons |
| `.ax(Role::Checkbox)` | what assistive tech calls the node; see Accessibility |
| `.ax_id(s)`, `.ax_value(v)`, `.ax_subrole("AXOutlineRow")`, `.ax_level(n)`, `.ax_selected(b)`, `.ax_hidden()` | its identifier, value, subrole, outline depth and selection, or leaving it and what's in it out |
| `.titlebar_drag()` | dragging this node moves the window |
| `.passthrough()` | the pointer looks through this node, and through anything inside it with no handler, hover, cursor or `.opaque()`; for overlays and drag ghosts |
| `.opaque()` | a hit target with or without handlers, hiding what's beneath it, its ancestors included, from everything but scrolling |
| `.below()` | on a native view: under the Metal view, showing where Coffee draws nothing. It never gets input, and its window has to be see-through (`.transparent()`, `.vibrancy(..)`, `.borderless()`); anything else panics |
| `.above_native()` | this node and everything in it draw in a second, transparent Metal layer over the window's hosted native views, which Coffee's drawing otherwise sits under: glyphs and labels over a glass view (`native::glass`, or an `NSGlassEffectView` of your own) (see "Hosted AppKit views"). What's inside draws after everything outside it, wherever it comes in the tree; hit testing, scrolling, focus and accessibility are the tree's, unchanged. A backdrop blur inside sees only that layer's own drawing |
| `.in_row()` | on a native switch, pop-up or text field: the look it has in a System Settings row — a mini switch, a pop-up as wide as its chosen row that shows its border under the pointer, a plain right-aligned field. A text field in a row also sends its text as it is typed, and again on Return or leaving it. Nothing on any other node, or on iOS |

**Size**

| method | effect |
|---|---|
| `w h` | fixed width and height |
| `w_full h_full size_full` | 100% of the parent |
| `w_frac(f) h_frac(f)` | a fraction (0..1) of the parent |
| `min_w min_h max_w max_h` | bounds |
| `aspect(r)` | width-to-height ratio |

**Flex**

| method | effect |
|---|---|
| `grow()` | takes the remaining space on the main axis, starting from its own padding and border (as CSS `flex: 1` does) |
| `shrink(f)` | how much it gives up when space is short; 0 means never |
| `row_dir() col_dir()` | sets the main axis |
| `wrap()` | wraps children onto new lines |
| `gap gap_x gap_y` | space between children |
| `items_start items_center items_end items_stretch` | cross-axis alignment of children |
| `justify_start justify_center justify_end justify_between justify_around justify_evenly` | main-axis distribution |
| `self_start self_center self_end` | this node's own cross-axis alignment |

Explicit sizes are rigid. Scroll containers give up space first.

**Spacing:** `p px py pt pr pb pl` for padding and `m mx my mt mr mb ml` for margin.

**Position:** `absolute()` takes the node out of the flow and places it against its
parent with `top right bottom left` or `inset(all)`. `center_x() center_y()` center
an absolute node.

**What's on top:** the tree's order. A node draws over the siblings before it, and the pointer finds the last one in
the tree, so for siblings in the same layer the two agree and there is no z-index. The exception is
`.above_native()`: it draws a node in a layer over all the rest, but the pointer still goes by the tree, so a later
sibling it covers takes the hit; put such a node last as well. To raise one of several siblings, such as a list row being
dragged, give it a `.key(..)`, take it out of the flow with `absolute()` and `top(..)`, and add it last: it keeps its key,
so its drag, its state and its transitions carry on ([recipe 41](recipes.md#41-a-list-reordered-by-dragging)).

**Overflow:** `indicators()` on a scroll container draws AppKit's overlay scroll bars over its content, off unless
asked for (see below). `clip()` clips children to the node's rounded bounds. `scroll_y()`,
`scroll_x()` and `scroll()` make it scroll, and need `.key(..)`. An axis rubber-bands only when
its content overflows the node, so a short page never bounces on either axis.
A coast after a flick is the platform's, on a Mac and on a phone. A finger landing on a moving
container stops it, and the tap under it still works.
`fade_edges(top, right, bottom, left)` clips like `clip()` (or keeps a scroll container
scrolling) and fades the children to clear over that many points in from each edge, on a
smoothstep, for a list scrolled under a bar or a long name that fades instead of ending in
"…"; 0 keeps an edge hard. Inside two faded nodes both fades apply, multiplied; a third,
further out, doesn't. `fade_strength(top, right, bottom, left)` says how clear each faded edge
goes at the very edge, 0..1 (default 1): a list scrolled 4 pt past an edge can fade over its
usual width but only a quarter of the way.

**Scroll bars.** `.indicators()` on a keyed `scroll_y()`, `scroll_x()` or `scroll()` container (or a `list`) gives it
AppKit's overlay scrollers, a bar for each axis that has something to scroll, drawn over the content in the
container's own clip. A bar appears when the container scrolls (a gesture, momentum, `scroll_to`, a drag of the
knob), holds 0.5 s and fades out over 0.2 s. With the pointer over its strip along the right or bottom edge it
shows its track and a wider knob, and stays while the pointer is there. Press on the knob and drag to scroll;
press in the track off the knob to page toward the pointer. Where the system asks for legacy scrollers ("Show
scroll bars: Always", or Automatic with a mouse) the bars stay on screen with their tracks and don't fade; the
content isn't narrowed to make room, so it runs under the bar. A press or hover in a bar's strip goes to the bar,
not to what's beneath it. Light and dark follow the window's appearance. No frames run while the bars are idle.

**Look**

| method | effect |
|---|---|
| `bg(color)` | background |
| `border(w, color)`, `border_t(w, color)`, `border_r(w, color)`, `border_b(w, color)`, `border_l(w, color)` | borders |
| `rounded(r)`, `rounded_full()`, `corners(tl, tr, br, bl)` | corner radii |
| `circular()` | this node's corners are circular arcs (`Curve::Circular`) instead of the default continuous curve (`Curve::Continuous`); the border, clip, image, backdrop blur and shadow follow either. A continuous corner of unequal radii across its two axes uses the smaller |
| `layer_corners()` | continuous corners with the edge of a Core Animation layer's corner (`Curve::Layer`): the same curve as the default, antialiased as a ramp across the edge's slope. For a control that has to match a layer with `cornerCurve = continuous` |
| `opacity(0..1)` | opacity |
| `shadow(Shadow::SMALL)` | `Shadow::NONE/SMALL/FLOAT`, or `Shadow { x, y, blur, spread, color }` |
| `bg_gradient(Gradient::linear(90.0, &[(0.0, a), (1.0, b)]))` | a gradient over `bg`, spanning the node's box; see Gradients below |
| `backdrop_blur(r)` | blurs whatever is behind the node |
| `content_blur(r)` | blurs the node and everything in it, as one picture; `r` is the Gaussian's standard deviation in points. See Effects below, for this and the next seven |
| `scale(f)`, `scale_from(f, Anchor::Bottom)` | the picture's size about its centre, or about an `Anchor`: `Center`, or the middle of its `Top` or `Bottom` edge |
| `rotate(deg)` | turns the picture about its centre, clockwise |
| `spin(seconds)` | turns the picture about its centre without end, clockwise, once every `seconds`; for spinners |
| `breathe(seconds, low)` | fades the picture to `low` (0 to 1) of its opacity and back without end, once every `seconds`; for status marks |
| `tilt_x(deg)` | turns the picture about its horizontal centre line, in perspective: the bottom comes nearer, and at 90 it's edge-on and gone |
| `offset(dx, dy)` | moves the picture right and down |
| `invisible()` | keeps its space, but isn't drawn or clickable |
| `cursor(Cursor::Pointer)` | `Arrow Pointer Text TextVertical ResizeX ResizeY ResizeNwse ResizeNesw Grab Grabbing NotAllowed DragCopy DragLink ContextualMenu Crosshair ZoomIn ZoomOut Disappear`, or `Cursor::image(&pixels, hotspot)`; works in a window that isn't key too. `ResizeNwse` and `ResizeNesw` are the diagonals for a frame's corners |

**Effects:** `content_blur`, `scale`, `rotate`, `tilt_x` and `offset` change the picture of a node and everything in
it, and animate with `.transition(..)` as `opacity` does. Layout never changes, so siblings stay where they are.

- However you chain them, they apply in one order: offset, blur, opacity, tilt, rotate, then scale. An offset is
  therefore scaled and turned with the rest. For another order, put one on a node around the other. Tilt and rotation are always
  about the centre of the node's box; only scale takes an `Anchor`.
- While a blur, tilt, rotation, scale or breath is in play, the subtree is drawn into a texture at its normal size, and
  that is blurred, faded and drawn once: enlarged text is soft, and `.opacity(..)` on the same node fades
  the whole, where on its own it fades each thing in it, so overlaps show. At rest (0, or a
  scale of 1) the node draws exactly as it would without them and the textures are freed, so end on the resting value.
  An offset alone needs no texture, and moves by whole pixels.
- The blur, and any shadow inside, may spill outside the node's box; an ancestor's clip still cuts it. A node whose own
  box is outside that clip is drawn if its effect brings it in, but `list` and `masonry` build only the items laid out in view.
- A negative scale draws the picture upside down and mirrored; `scale(0)` draws nothing.
- Clicks, `e.pos` (in the node's own points), `cx.anchor` and accessibility frames follow offset, scale and
  rotation; a rotated node's frame is the upright box around it. Tilt doesn't move any of them: they use the untilted box. Blur doesn't widen them.
  A rotated clip takes hits as the upright box around it when what's in it has an effect of its own in play, so there a click just
  outside the slanted edge still lands.
- A hosted native view (`native::..`) in the subtree moves with `offset` but is not blurred, scaled, turned or tilted.
  `backdrop_blur` inside a node with an effect in play sees only what that node drew, and `above_native()` content inside it
  is part of its picture rather than over the native views.
- `spin` turns on from the `rotate` angle, in the same place in that order. Its period isn't animated, and nodes with
  one period turn in step. Clicks, `cx.anchor` and accessibility use the unturned box.
- `breathe` multiplies the node's `opacity(..)` by a wave from `low` to 1 and back, held in 12 steps of `seconds / 12`
  each. Neither number is animated. It runs on `spin`'s clock, so nodes with one period breathe in step. Layout and
  clicks are as without it.
- A node spins or breathes, not both: the later of `spin` and `breathe` replaces the earlier. `breathe` keeps `seconds`
  to the millisecond, from 0.001 to 8388, and `low` to 1/255.
- On a Mac the system turns a spinning picture and fades a breathing one where it can: Coffee draws it once into a layer
  of its own, and an otherwise still window draws no more frames. Coffee draws it itself whenever the layer could show a
  wrong pixel, a spinner with a frame each refresh as for any animation, a breath with a frame as each of its steps comes:
  - Something painted later reaches into the circle a spinning picture sweeps, or into a breathing picture's own box
    (what it paints, and a pixel or two round that). Each glyph counts as reaching a few ems round where it starts, so
    text painted just after a mark can be enough. A later rotated, scaled, tilted or blurred element counts as covering
    all its clipping parent shows, so without a clipping parent it makes Coffee draw the mark itself wherever it is.
  - A clipping parent or the window's edge cuts that circle or box, or the parent has rounded corners or faded edges.
  - The node is inside another effect, has a blur, tilt or scale itself, or is over 512 pixels wide or tall. Or
    something in it has an effect, a backdrop blur or `plus_lighter` colour.
  - A node that breathes is also rotated.
  - Any one spinner or breath in the window falls under these rules: then Coffee draws every one. One that can't show
    doesn't count: one that is fully transparent, paints nothing or is wholly out of view. With a blur, tilt or scale,
    only full transparency or a clipping parent that is out of view takes it out. Inside another effect it always
    counts.
  - The window hosts a native view or is `wide_gamut()`, it's being resized by hand, any spinner or breath in the window
    is `above_native()` (then Coffee draws every one, even those below), or this is iOS.
- A hot update doesn't carry effect values on: the new build's nodes start at the ones it renders.
- Coffee doesn't drop them under Reduce Motion: as with any transition, that's your app's decision.
- In a browser only `offset` works; the rest draw as if at rest.

**Images:** `fill()` covers the box and crops (the default), `contain()` fits inside
with letterboxing, and `stretch()` ignores the aspect ratio. `grayscale()` draws an image by
its luminance, in shades of gray. `tint(color)` draws an image's alpha in `color` and ignores its
own colours, for a template icon (a black PDF, or a PNG of one colour) in light and dark: pass a
colour chosen from `cx.is_dark()`.

**Text**

| method | effect |
|---|---|
| `color(c)` | text color, or the tint for a symbol |
| `size(pt)` | font size (also sizes symbols) |
| `font(Font::MONO)` | the font; see Fonts below |
| `weight(100..900)` | continuous on variable fonts |
| `bold() medium() italic() mono()` | shorthands |
| `tracking(pt)` | extra space between characters |
| `line_height(mult)` | line height as a multiple of the size |
| `text_center() text_end()` | alignment |
| `truncate()` | one line, ending in "…" |
| `lines(n)` | at most n lines |
| `stroke(pt)` | synthetic bold by outlining the glyphs |
| `font_smoothing(false)` | draws the glyphs without font smoothing: thinner stems; on by default |
| `placeholder(s)` | for an empty `input` |
| `selection_color(c)` | an `input` or `editor`'s selection background while it has focus (default the system blue; in a window that is not key it stays grey; a field focus has left shows no selection) |
| `caret_color(c)` | an `input` or `editor`'s caret: 2 pt wide, fading in and out as AppKit's does (whole for half a second after an edit, then about every 0.72 s); default the system's accent colour, as it resolves in the window's appearance |
| `caret_height(h)` | how tall that caret is, in points, centred on the line it sits on; unsaid it is the line's own height. Only what is drawn changes, the text and its line stay put |
| `pass_vertical_arrows()` | a single-line `input` leaves Up and Down pressed with Shift or Option (and without Command or Control) to the app's `on_key("shift-up")`, `"alt-up"`, `"shift-alt-up"` and the Down chords instead of taking them (AppKit's key bindings turn them into selecting to the start or end and moving the caret there): a number field that steps by them. Plain Up and Down already go to the app from a single-line input; an `editor` keeps all of them for its line motion, with or without this; any other chord, and every input without it, stays the input's |
| `pass_backspace_at_start()` | an `input` or `editor` leaves a Backspace that finds nothing to delete (the caret at the start, nothing selected, no IME composition) to the app's `on_key("backspace")` handlers instead of taking it; any other Backspace, and every Backspace of a field without it, stays the field's |
| `edit_command(f)` | an `input` or `editor` asks `f(text, selection, command)` before taking an editing command, where `command` is AppKit's selector name (`"insertNewline:"`, `"insertTab:"`, `"insertBacktab:"`); `f` returns `Some(TextEdit { range, replacement, selection })` to replace `range` with `replacement` as one undo step (byte offsets; `selection` is in the new text) and select `selection`, or `None` to let the field handle the command. Not called during an IME composition; a single-line input turns line breaks in `replacement` into spaces |
| `line_style(f)` | an `editor` draws each line as `f(line)` says, returning `LineStyle { hang, indent: (spaces, advance), marker: Some((at, '•')) }`: wrapped rows start under the text after the line's first `hang` bytes, its first `spaces` spaces advance `advance` points each, and the character at byte `at` is drawn as another of the same UTF-16 length; `LineStyle::default()` changes nothing. Only the drawing changes: the caret, selection, copying, undo and `on_change` keep the stored text. `f` depends on the line alone and runs only when text changes. Mac and iOS; a right-to-left line, and every line in the browser, draws plain |

**Mixed-style text.** `rich(..)` takes `span(..)` pieces and wraps them as one paragraph. The node's own text styles (`size`, `font`, `weight`, `italic`, `color`, `tracking`, `line_height`, `lines`, `truncate`, `text_center`, `text_end`, `stroke`, `font_smoothing`) apply to the whole paragraph; a span's override wins for its piece. Each span can set its own `color`, `size`, `font`, `mono`, `weight`, `bold`, `medium`, `italic`, a background `bg` with `rounded`, `underline`, `strikethrough`, and the pointer `cursor` over it. A click, press, right click or pointer move on the rich node reports which span is under the pointer in `e.span`, counting from 0, so a link is just a span with a cursor and an `on_click` that checks `e.span`:

```rust
let paragraph = rich([
    span("Fixed in "),
    span("main").mono().color(rgb(0x4c9aff)).underline().cursor(Cursor::Pointer),
])
.on_click(|_: &mut App, e, cx| {
    if e.span == Some(1) {
        cx.open_url("https://example.com/main");
    }
});
```

**State styling and animation**

| method | effect |
|---|---|
| `.hover(\|n\| n.bg(..))` | styles applied while the pointer is over the node |
| `.active(\|n\| ..)` | styles applied while it's pressed |
| `.transition(Spring::SNAPPY)` | animates style changes (size, position, color, opacity, blur, scale, rotation...); needs `.key(..)` if siblings move. Springs: `NONE SNAPPY SMOOTH BOUNCY`, or `Spring { duration, damping }` |

## Events

Every handler is `Fn(&mut V, &Event, &mut Cx)`, where `V` is the view that rendered
the node. After it runs, that view re-renders. Library code hosted under many views, which
can't name the one rendering it, writes `|_: &mut AnyView, e, cx| ..`: it runs under any
view, with an empty placeholder for `this`, on any handler.

| handler | fires | read from `e` |
|---|---|---|
| `on_press` | the left button goes down; stops nothing: every `on_press` under the pointer runs, innermost first, and the click and drag still happen. Focus has already moved, so `cx.focus` here sticks | `pos`, `mods`, `clicks` |
| `on_click` | click | `clicks` (2 = double-click), `pos`, `mods` (held at the press, the release or both) |
| `on_right_click` | right-click or control-click, or on a Mac VoiceOver's "show menu" (VO-Shift-M) on the node or an element drawn in it | `pos`; call `cx.context_menu(..)` from here |
| `on_preload` | after `.key(id)`, a likely next target or a left press asks for a read, or an unfinished read is no longer wanted (Cargo feature `preheat`, macOS) | `phase` (`Began` or `Cancelled`), `value` (confidence from 0 to 1 on `Began`) |
| `on_hover` | pointer enters or leaves | `value` (1 entering, 0 leaving), `mods` |
| `on_drag` | dragging the node: `Began` at the press, then `Changed` per move; a press that travelled 2 points doesn't click | `phase` (`Began Changed Ended`), `pos` (node-local, even outside), `mods` |
| `on_middle_drag` | the middle button drags the node: `Began` at the press, `Changed` per move, `Ended` at the release; only the innermost node under the pointer with one takes the press, and no other handler hears of the middle button | `phase`, `pos` (node-local, even outside), `mods` |
| `on_change` | input text or control value changed | `text` or `value`, plus `phase` for sliders |
| `on_ax_action(name, f)` | Adds a named VoiceOver action to a painted element on Mac, independently of presses and menus | — |
| `on_ax_select` | On Mac, requests selection on a painted node with `.ax_selected(..)`. Also handles its AXPress instead of a click | `value` (1 select, 0 deselect) |
| `on_adjust` | VoiceOver raises or lowers a control you draw yourself, such as a node with `.ax(Role::Slider)`; change the value by one step. On a Mac only; the native controls do this themselves | `value` (1 up, -1 down) |
| `on_commit` | an `input` is committed by Enter (the key goes no further), or an `input` or `editor` loses focus after its text was edited; an `editor` takes Enter as a newline. Also when its window closes with it focused and edited | `text` (its text), `key` ("enter", or empty for focus leaving) |
| `on_focus` | this keyed node gets keyboard focus (a click on an input or editor, `cx.focus`, `cx.default_focus`); runs after the frame that shows the node if it wasn't in the tree yet. It follows the window's focus, not whether the window is key | |
| `on_blur` | this keyed node loses focus, to another node or none; a focused node that has left the tree hears nothing | |
| `on_key(chord, f)` | `chord` pressed while focus is inside the node; a key is named by the character it types with no modifiers (`"o"` for shift-cmd-o), except that on a layout whose character is not Latin (Cyrillic, Greek, Hebrew, Arabic, kana) it is named by the ANSI key at its place, so the key that types я on a Russian layout is `"z"` and `cmd-z` fires on it, as the system matches shortcuts there (`text` stays the typed я) | `key` (the chord), `mods`, `text`, `repeat` (true for the auto-repeats of a held key) |
| `on_key_up(chord, f)` | the key comes up, for a key that went down in this window, matched against the chord it went down with (letting go of shift first still fires `on_key_up("shift-a", ..)`); a window that stops being key with the key still down gets it then | `key` (the chord it went down with), `mods` (held now), `text` |
| `on_any_key` | any key press no `on_key` took, while focus is inside the node; for type-to-select | `key` (the bare key: `"a"`, `"down"`), `mods`, `text` (empty for keys that type nothing: enter, arrows, escape) |
| `on_drop` | a drag landed on the node, the innermost with an `on_drop` | `paths` (`for p in &e.paths`, `e.paths.len()`, `e.paths[0]`): files, a promised file once written, image data as a file, or a web link as its URL; empty for an `on_drag` in this window; `mods`, `pos` |
| `on_pinch` | pinch over the node: a trackpad's, or two fingers on a phone | `value` (scale by `1.0 + value`), `phase`; a two-finger double-tap arrives as `clicks == 2` |
| `on_move` | the pointer moves over the node with no button held, for every node under it; a held press reports through `on_drag` | `pos`, `mods` |
| `on_wheel` | each scroll wheel or trackpad scroll event over the node, which takes the gesture, momentum included, from any scroll container beneath it; a scroll container inside it keeps the gestures that begin over it | `delta` as AppKit reports it (positive `y` when the content should move down), in lines unless `precise`; `phase`, `momentum` (a wheel has neither), `mods`, `pos` |
| `on_scroll` | a keyed scroll container or list moved: once per frame its offset changed (gesture, momentum, bounce, `scroll_to`), before that frame renders, so what it changes shows in the same frame | read `cx.scroll(key)` |
| `on_drag_over` | a drag is over the node, from outside or an `on_drag` in this window | `phase` (`Began` entering, `Changed` while over, `Ended` leaving), `pos`, `mods`, and for a drag from outside, `paths` (none yet for what only exists once it lands: promises, image data) |

Enable `features = ["preheat"]` on the `instant-coffee` dependency (off by default; inert on iOS and
web). Give each target a unique, stable key. A pointer approach inside this window, keyboard
focus moved by Tab or an arrow, or a left press can start a read. **Reads only:** never play,
buy, delete, mark as read, sign out, or send a GET with an effect. `on_click` still runs as
usual: take cached data, join work under way or start the read yourself.

`cx.preloaded(id)` (`id: impl Display`) tells this window the read ended, successfully or not.
Use the same key as `.key(id)`. Don't report a cancelled read. A forgotten completion frees
its slot on the next event after ten seconds; this doesn't stop the app's work. A removed
target, a closing window or a hot update cancels outstanding preloads while the view is live.

To draw what the predictor sees, `cx.preheat_scene(&mut scene)` copies this window's state into a
`coffee::preheat::Scene` you keep between frames: `now_ms`; `trail`, the movement's samples as
`(t, x, y)`; `aim`, where it is expected to end (`Aimed { x, y, ux, uy, along, across }`: a centre,
a unit direction and the spread along and across it); and `targets`, each `Target { id, x, y, w, h }`
in window points with its share from 0 to 1. `Cx::preheat_id(key)` is the `id` of the target keyed
`.key(key)`. It changes and scores nothing, and returns false off macOS or with no targets.

`Event` fields: `pos`, `window_pos` (`Point`), `delta` (`Point`), `precise` (`bool`), `phase`,
`momentum` (`Phase`), `text` (`&str`), `value` (`f32`), `paths` (`Paths`), `mods`
(`Mods { cmd, shift, alt, ctrl }`), `clicks` (`u32`), `key` (`&str`), `repeat` (`bool`), `button` (`usize`),
`suppressed` (`bool`), `span` (`Option<usize>`). Fields that don't
apply to the event hold their defaults.

**Touches.** On a phone a finger is the pointer: it goes down, moves and lifts as the left button, so
`on_press`, `on_click` and `on_drag` are a touch's. A long press is the right click, which is why
`on_right_click` and `cx.context_menu` work unchanged. Two taps close in time are a double click
(`e.clicks == 2`), and a finger that travels 8 points stops being a click and becomes a scroll. A finger
has no hover, so `on_hover` and `on_move` fire only for an iPad's trackpad or mouse; `on_pinch` comes from
the two-finger pinch. A lifted flick coasts on the system's curve, and a finger landing on a coasting
list stops it dead. A drag that begins on a system control is that control's, not the list's: on a
`native::tab_bar` it moves the selection however the thumb drifts, and a sideways drag on a
`native::segmented`, `native::switch` or `native::slider` moves the control.

`Phase` values: `None`, `MayBegin`, `Began`, `Changed`, `Ended`, `Cancelled`.

**Hosted AppKit views.** `native::view` and `native::keyed` put your own NSViews in the tree.

```rust
// In render or a list's .item(..). Key a row by what it shows, not its index, so a recycled row
// can't show another row's control.
let field = native::keyed(format!("name-{id}"), || make_field());   // make returns a +1 view; Coffee takes it
unsafe { native::view(field) }.w(120).h(22).on_change(|this: &mut App, e, _| this.name = e.text.to_string())
```

| item | what it does |
|---|---|
| `native::keyed(key, make)` | the same key next frame is the same view. `make` returns a view you own (+1); Coffee takes that reference and releases it when the view is removed. A view whose node wasn't painted is removed, so a row scrolled out of a `list` goes; one scrolled out of a plain `scroll_y` stays, hidden, keeping its edit and first responder |
| `native::send(view, value, text)` | fires the `on_change` of the node hosting `view`, with `e.value`, `e.text`, and `e.phase` Ended if the mouse just came up, else Changed. If the app is busy it runs on the next turn, so read the control's value in its action first. A send always lands: if the node left by then, the handler it had still runs, unless its view was released |
| `native::on_removed(f)` | `f(view)` runs for each view of yours removed, after it leaves the window and before Coffee lets go, to drop what you keep per view. One slot; a later call replaces it |
| `native::on_placed(view, f)` | `f(view, cx)` runs each frame `view` is placed, in that frame's transaction, with `cx.this_window()` its window, so it can follow `cx.scroll(key)` with nothing rendering. Its changes land with Coffee's drawing when Coffee moved or changed a hosted view that frame, or `f` changed `view`'s frame; otherwise the frame presents plainly and they go with the run loop's commit. Call it while building; removal drops it |

On iOS the same four put `UIView`s in the tree, placed and diffed the same way. A hosted UIKit control
takes its own touches and, while it is first responder, its own keys, exactly as a `UITextField` does
in a UIKit app, and `.on_change` gets its `e.value` or `e.text` as on a Mac. Tab order, `.opacity(..)`
and the clip containers are the same.

**Coffee's content over a hosted view.** A hosted view sits above the Metal layer, so Coffee's own
drawing is under it: a glass view (`NSGlassEffectView`) over a Coffee glyph would blur it. Mark the
glyphs and labels `.above_native()` and they draw in a second Metal layer over the hosted views
instead, with the glass between the two layers, so the glass's backdrop is what Coffee drew under it
and the glyphs are crisp over the glass. The second layer is made by the first frame that has such a
node and hidden (its drawables freed) when none is left; it is one extra layer per window, never
more, it lets every hit through to the views under it, and it isn't read out to assistive tech. A
window with no `.above_native()` node has no second layer. `d.pixels()`, `coffee shot` and the
test driver's `shot` composite both layers (`coffee shot` puts the hosted views between them).

A click on a hosted view is AppKit's; Coffee sees only what the view declines. A mouse-down Coffee
handles takes first responder back. While a hosted control has first responder its keys are its
own, and what it passes up never reaches `on_key`. Tab goes through the hosted views in paint order
and back to Coffee. VoiceOver finds each where its node is painted; see Accessibility.
`.opacity(o)` applies to them. Each sits in a clip container reaching 16 points past it and cut
where Coffee cuts its own drawing, so a focus ring or shadow AppKit draws outside the view shows
unless a scroller or `.clip()` cuts there; while nothing cuts the view itself the container doesn't
clip at all, as in a plain AppKit window.

**Chords** are modifiers (`cmd`, `shift`, `alt` or `opt`, `ctrl`, in any order)
joined by `-`, ending in a single character or one of: `enter tab space backspace
delete escape left right up down home end pageup pagedown f1 … f12`. Examples:
`"cmd-f"`, `"shift-cmd-o"`, `"escape"`, `"cmd--"`, `"cmd-="`. A wrong name panics in
debug builds and suggests the right one. On a phone a left-edge swipe fires `"cmd-["`,
the system Back chord, so one `.on_key("cmd-[", ..)` serves a Mac, an iPad's
hardware keyboard and an iPhone's swipe.

**Key routing:**
- Keys go to the focused node's `on_key` handlers, then its ancestors' (innermost
  first), stopping at the first handler unless it calls `cx.propagate()`. A key none
  of them took goes the same way through `on_any_key`.
- A key the menu bar has a row for finds the row as the app has it when the key comes: its menu is
  read first, so a row that changed since the bar was last shown is current. The driver's `key` does the same.
- A key coming up goes the same way through `on_key_up`, but only a key that went down in the
  window reaches it: one a text field ate, or the menu bar took, has no key-up for the app.
- With nothing focused, only the root node gets keys, or the node `cx.default_focus` names.
- A focused `input` keeps its editing keys and passes on enter, tab, up, down, page
  up/down and escape. An `editor` passes on escape and shift-tab.
- Clicking a non-input clears focus (back to `cx.default_focus`, if one is set).
- Menu bar shortcuts get real key presses first. The Edit menu's Undo, Redo, Cut, Copy, Paste,
  Paste and Match Style and Select All are the exception with no text field focused (neither Coffee's nor a hosted
  AppKit one, which takes them itself): their shortcuts reach `on_key`
  where the app binds them (⌘A selecting a list), and choosing the item runs that `on_key` too.
  A hosted AppKit field being edited takes Cut, Copy, Paste and Select All from a row the app made with that shortcut, as it would from a stock row, and the row's handler does not run (Undo and
  Redo stay the app's: a field editor's own are not asked).

## Cx

`Cx` is passed to setup, renders and handlers.

| method | does |
|---|---|
| `cx.new(value)` | creates an entity |
| `cx.entity::<V>() -> Entity<V>` | the entity whose render, handler, or callback is running, for handing yourself to `spawn`, `after`, `every`, `on_message`, `open_panel`: `cx.spawn(&cx.entity(), work, \|this: &mut V, r, cx\| ..)`; panics (naming the right type) outside one or for the wrong type |
| `cx.window(Window, entity) -> WindowId` | opens a window showing that view, in setup or from any handler, at any time; an `entity.update` right after it runs with `this_window` being the new window |
| `cx.close_window(id)` | closes it, as its red button does; from its own handler it finishes when the handler returns |
| `cx.on_window_closed(id, &entity, \|this, cx\| ..)` | runs once when that window closes, by the red button or by code, before its views are released |
| `cx.on_should_close(id, &entity, \|this, cx\| -> bool)` | asked when the red button, Cmd-W, Window > Close or `performClose:` would close the window; `false` keeps it open (ask the user, then `cx.close_window(id)`, which doesn't ask again). `cx.this_window()` is that window. One per window; a later call replaces it |
| `cx.set_document(id, Some(path), edited)` | the file the window stands for (its icon in the title bar) and whether it has unsaved changes (the dot in the close button); `None` and `false` clear them |
| `cx.toggle_full_screen(id)`, `cx.is_full_screen()` | enters or leaves full screen as the green button does; whether `this_window` is in it or entering it (a view that reads it re-renders when the window resizes) |
| `cx.this_window() -> WindowId` | the window whose render or handler is running; a view's timer, spawn, message or panel callback counts as that view's handler. Otherwise the key window, or failing that the newest. With no window open, an id that's already closed |
| `cx.key_window() -> Option<WindowId>` | the window keystrokes go to, if it's one of this app's |
| `cx.is_headless() -> bool` | whether this is a test run (`run_test`): nothing comes on screen, and `activate_window` only makes a window key |
| `cx.windows() -> Vec<WindowId>` | every open window, front to back; panels and windows that aren't on screen, which AppKit doesn't order, follow the rest, oldest first |
| `cx.ns_window(id) -> *mut c_void`, `cx.ns_view(id) -> *mut c_void` | its NSWindow, and the NSView that hosts the Metal layer, for what Coffee doesn't wrap; null once it has closed. The view can move into your own hierarchy, such as a split view's pane, even sized larger than the pane. On iOS the same pointers are the window's UIWindow and UIView, also named `cx.ui_window(id)` and `cx.ui_view(id)` |
| `cx.set_title(id, "Title")` | sets its title |
| `cx.set_vibrancy(id, Some(Material::Sidebar))`, `cx.set_vibrancy(id, None)` | changes the material the window shows through, or makes it opaque again; a window opened `.transparent()` or `.borderless()`, or hosting a `.below()` view, stays see-through and only hides the material |
| `cx.begin_sheet(parent, sheet)`, `cx.sheet_parent(sheet)` | makes `sheet`, a window opened with `.hidden()`, a sheet of `parent`: attached at its top, `parent` dimmed and out of reach until `cx.close_window(sheet)`. It attaches at the end of the turn, once the sheet's first frame is drawn, and only while `parent` is on screen: with a hidden parent AppKit would put both windows on screen, so nothing is begun and `sheet_parent(sheet)` is what reports the pair. Position and dimming come from AppKit and show only on a real screen |
| `cx.activate_window(id)` | brings it to the front and makes it key, with the app active; also how a `.hidden()` window comes on screen. Asked for from inside a press in a window of the same tab group (an `on_press` that switches documents), it comes forward when the button is up, because AppKit leaves both windows on screen otherwise. In a test run (`run_test`) nothing comes on screen: the window only becomes the key window (`key_window()` and `is_key_window()` say so, the window that was key loses it), and closing it gives key back to the window that had it before, the one made key last of those still open |
| `cx.set_corner_radius(id, Some(26.0))`, `cx.corner_radius(id)`, `cx.system_corner_radius(id)` | the window's corner radius, which the window server applies to its clip and shadow at once, so setting it each frame animates it; `None` goes back to the system's, read with `system_corner_radius`. Private AppKit API: on a macOS without it, setting does nothing |
| `cx.window_frame(id) -> Rect`, `cx.set_window_frame(id, rect)`, `cx.animate_window_frame(id, rect, seconds)` | its frame, titlebar included: `x`, `y` is its top-left in points from the main screen's top-left, as in `.position`. `window_size` sees a new size right away. `animate_window_frame` moves and sizes it as `set_window_frame` does over `seconds`, eased by AppKit; the window is laid out and drawn at every step, so `window_size` reads the size it has reached |
| `cx.scale_factor() -> f32` | device pixels per point of `this_window`, or of the main screen with none open; a view that reads it re-renders when it changes |
| `cx.draw_now(id)` | draws it now and sends the frame to the window server before returning, whether or not anything changed: inside an AppKit tracking loop or layout pass, or for a `.hidden()` window about to come on screen. A third draw before the run loop turns waits for the display's next tick. From a render, or a handler of a view it shows, it draws as that handler's turn ends |
| `cx.stay_open_without_windows()` | keeps the app running after its last window closes |
| `cx.open_url(url)` | opens `url` with the system's handler for it: a web page in the default browser. In a test run (`run_test`) nothing opens; `Driver::opened_urls()` returns what was asked |
| `cx.on_open_urls(&entity, \|this, urls: &[String], cx\| ..)` | the system asks the app to open URLs or files (as `file://` URLs); the ones that launched it arrive after setup |
| `cx.on_launched(&entity, \|this, to_open: bool, cx\| ..)` | once, when AppKit has finished launching (at once if it has); `to_open` is whether the system started the app to open documents (a double-clicked file, `open -a App file`), so `on_open_urls` is about to run: an app that opens an untitled window at start skips it then |
| `cx.on_reopen(&entity, \|this, cx\| ..)` | the user asks for the running app with no window on screen, by clicking its Dock icon, say |
| `cx.quit_after(Duration::from_millis(250))` | quitting orders the windows out first, so they play their close animation, and exits that much later; `on_quit` handlers run as it exits |
| `cx.on_should_quit(&entity, \|this, cx\| -> R)` | asked when the app is told to quit (Cmd-Q, the Dock, logging out, `coffee quit`), before anything closes; `R` is `bool` or `Quit`: `true`/`Quit::Yes` quits, `false`/`Quit::No` keeps the app running, `Quit::Later` holds the quit (AppKit's `NSTerminateLater`) while the app asks with a sheet. One per app; a later call replaces it |
| `cx.reply_to_quit(bool)` | answers a quit held by `Quit::Later`: `true` quits (then `on_quit` runs), `false` keeps the app running. Called inside the `on_should_quit` handler it is that handler's answer; with no quit waiting it panics |
| `cx.on_quit(&entity, \|this, cx\| ..)` | the app is quitting, with its windows still open; it must finish before it returns |
| `cx.login_item() -> LoginItem` | whether the app opens at login, from `SMAppService.mainApp`: `LoginItem::Off` (not registered, as an app that never was reads), `On` (enabled), `NeedsApproval` (registered, and the user has yet to allow it in System Settings > General > Login Items) or `Unavailable` (the process isn't running from an `.app` bundle, as under `cargo run`, or the system answers something Coffee doesn't know). The system is asked on every call and Coffee watches nothing, so read it when you show it and again in `on_activate`, not in every render. In a test run (`run_test`) it is kept in memory and nothing is registered. On iOS: `Unavailable` |
| `cx.set_login_item(on) -> Result<LoginItem, String>` | registers (`true`) or unregisters the app bundle it is called from, does nothing if it is so already, and returns where that leaves it; `Err` holds the system's error text. Outside an `.app` bundle (`cargo run`, say) nothing is registered: `true` is an `Err` that says to build the app, `false` changes nothing. On iOS: changes nothing and returns `Ok(Unavailable)` |
| `cx.opened_at_login() -> bool` | whether the system opened the app as a login item, as the launch Apple event says. Known once the app has launched: read it in `on_launched` or later; in setup it panics (a hot update's setup, run long after launch, may read it). On iOS: `false` |
| `cx.dock_icon() -> bool` | whether the app has a Dock icon, and with it an app-switcher entry and a menu bar (the regular activation policy, against the accessory one). On iOS: `false` |
| `cx.set_dock_icon(shown)` | shows or hides the Dock icon while the app runs. An app whose Info.plist has `LSUIElement` starts without one, as one that called `coffee::accessory()` does. Showing takes effect at once; hiding on the next turn of the main loop, so `on_window_closed` can call it, and showing it again before then cancels the hide (`dock_icon()` reports what was last asked for). When to have one is the app's rule. In a test run no icon ever shows. On iOS: nothing |
| `cx.is_key_window() -> bool` | whether `this_window` is the key window; a view that reads it re-renders when that changes |
| `cx.is_dark() -> bool` | whether `this_window` draws in a dark appearance (the system's, or one set on NSApp or the window); a view that reads it re-renders when it flips, so colours picked from it follow the system |
| `cx.accent_color() -> Color` | the system's accent colour in `this_window`'s appearance, for selected rows and highlights; a view that reads it re-renders when the appearance changes |
| `cx.release(entity)` | frees an entity now; its handle's `is_alive` goes false, and handlers, timers, spawn results and messages aimed at it do nothing. A `view(&entity)` left in a render draws nothing. Releasing a window's root closes the window |
| `cx.window_size() -> Size` | the size of `this_window`; a view that reads it re-renders on resize |
| `cx.safe_area() -> Insets`, `cx.keyboard_inset() -> f32` | what a phone's edges cover (`top` the Dynamic Island and status bar, `bottom` the home indicator or the software keyboard), and how much of the window's bottom the software keyboard hides, in points; both zero on a Mac, and a view that reads either re-renders when they change. A keyboard that appears scrolls the focused input's scroll container up so the field stays above it |
| `cx.haptic(Haptic::Light)` | plays a system haptic: an impact (`Light`, `Medium`, `Heavy`, `Soft`, `Rigid`), a `Selection` tick, or a `Success`/`Warning`/`Error` notification's two or three taps. Nothing on a Mac |
| `cx.text_scale() -> f32` | the Dynamic Type text scale the user has chosen: 1.0 at the default iOS text size, larger at the sizes under Settings > Display & Brightness and Accessibility, and always 1.0 on a Mac, so `.size(13.0 * cx.text_scale())` is 13 pt there and larger where the user asked |
| `cx.share(text, anchor)` | opens the system share sheet for `text`, a message or a URL (`impl Display`, so a `format!` works): `UIActivityViewController` on iOS, a popover on an iPad, the system share picker on a Mac. `anchor` is the rect it points at when the platform wants one (`Some(cx.anchor("share").unwrap())`); `None` leaves the placing to the system |
| `cx.focus("key")`, `cx.focus_range("key", 1..3)`, `cx.blur()` | moves keyboard focus in `this_window` to a keyed node (an input's text gets selected, every time; `cx.focus_range` selects just that byte range of a Coffee input, clamped to the text and onto a character boundary, while a native field still selects all of its text; any other node just takes the keys), or clears it; works on a node that appears later in the same handler |
| `cx.focus_next()`, `cx.focus_previous()` | moves focus in `this_window` to the next or previous input in paint order, wrapping, as Tab and Shift-Tab do when no `on_key` takes them: the input left commits if edited, the one reached has its text selected; an input that is `passthrough` or clipped away is skipped; with nothing focused they take the first or the last |
| `cx.default_focus("key")` | where focus goes in `this_window` whenever it would otherwise clear: a click on anything that isn't an input, `cx.blur()`, or the focused node leaving the tree; takes focus now if nothing has it. For a main view that keeps the keys whenever no field has them |
| `cx.insert_text("key", "text") -> Option<String>` | pastes `text` into the input with that key in `this_window`, over its selection or at its caret, as ⌘V does (one undo step), and returns the input's new text for the view to keep as its value; `on_change` does not run, so a handler of the view that owns the input can call it. The input keeps its caret and selection while the keyboard is elsewhere, so a button beside it can add a token where the caret was. `None` when the window has no such input |
| `cx.is_focused("key") -> bool` | whether that node has focus in `this_window`; a view that reads it re-renders when focus moves |
| `cx.propagate()` | inside `on_key`: lets outer handlers see this key too |
| `cx.scroll_to("key", pt(x, y), animated)` | scrolls a keyed scroll container or list in `this_window`; `animated` eases like AppKit |
| `cx.scroll_offset("key") -> Point` | where it's scrolled in `this_window`, including a pending `scroll_to`; kept while the node is out of the tree |
| `cx.scroll("key") -> Scroll` | `Scroll { offset: Point, viewport: Size, content: Size }`: `offset` as above, sizes as last drawn (all zero before the first paint); the furthest it scrolls is `content - viewport`, and past that or below 0 is the rubber band |
| `cx.rect("key") -> Option<Rect>` | where the node with that key in this view's own render (not a list's items) was laid out last frame, in window points before scrolling moves it; `None` until it has been or once it's gone; a view that reads it while rendering re-renders when it changes, a frame later, for something sized by what another node measured. A key is watched once a render has asked for it, so that first render gets `None` and the next has the rect, and a handler gets `None` for a key no render asked for: use `cx.anchor(key)` there |
| `cx.dragging() -> bool` | whether a drag is on in `this_window`: a press held on an `on_drag` node, moved or not, or a drag from outside over it, which is the case when `cx.pressed_at()` is none; a view that reads it while rendering re-renders when it changes |
| `cx.cancel_drag() -> bool` | ends the press in progress, for Esc or once it's an `NSDraggingSession`, which keeps the mouse-up: its `on_drag` gets no more events, not even `Ended`, no click follows, `cx.pressed_at()` goes none, and `on_drag_over` targets hear `Ended` when this turn ends; true if it ended an `on_drag` |
| `cx.current_event() -> *mut c_void` | the `NSEvent` being handled, for AppKit calls that need one such as `beginDraggingSessionWithItems:event:source:` from `on_drag`; null outside a real event (a timer, an inspector command) |
| `cx.mods() -> Mods` | the modifier keys held right now; a view that reads it while rendering re-renders when they change |
| `cx.pointer() -> Option<Point>` | where the pointer is in `this_window`, in window points, if it's over the window or a press that started there is still held |
| `cx.pressed_at() -> Option<Point>` | where the left button went down in `this_window`, in window points, until it comes up |
| `cx.next_frame(&entity)` | re-renders that view on the next display frame, for anything still moving; call it again from that render while it moves, and the display link pauses once nothing asks |
| `cx.slide("key", pt(x, y))` | moves the keyed node in `this_window`, and everything in it, `x, y` points from where layout put it, from this frame on, with no render or layout; hit testing and hover follow. Stays until slid again; `pt(0.0, 0.0)` puts it back. A node that clips moves its clip too, so slide what's inside the clip |
| `keep() -> Node` | returned from `render`, alone and before building any node: the view's last tree stands as it was, not built or laid out again, its handlers and keys unchanged. For a render whose content only moved, by `cx.slide`. Panics in a first render, after building, or used as a node |
| `cx.spawn(&entity, \|\| work(), \|this, result, cx\| ..)` | runs `work` on a background thread, then the second closure on the main thread |
| `cx.spawn_app(\|\| work(), \|result, cx\| ..)` | `spawn` with no entity, for a result that belongs to the app rather than a view |
| `cx.refresh_windows()` | re-renders every view of every open window, for something Coffee can't see change (an icon cache, a thumbnail, a setting); calls before the next frame are one re-render per window, and it costs nothing until called |
| `cx.after(dur, &entity, \|this, cx\| ..) -> Timer` | runs once after `dur`, unless its `Timer` is dropped first: keep it in your view or call `timer.detach()` |
| `cx.every(dur, &entity, \|this, cx\| ..) -> Timer` | runs repeatedly; dropping the `Timer` stops it, so keep it in your view, or call `timer.detach()` to fire and forget: it stops only with its entity |
| `cx.on_message(&entity, rx, \|this, msg, cx\| ..)` | delivers a channel's messages on the main thread, in order |
| `cx.open_panel(OpenPanel::files(), &entity, \|this, e, cx\| ..)` | the system open panel; paths arrive in `e.paths`; not called on cancel |
| `cx.save_panel(SavePanel::new().name("Untitled.txt"), &entity, \|this, e, cx\| ..)` | the system save panel; the one path arrives in `e.paths`; not called on cancel |
| `cx.alert(Alert::new("Save changes?").button("Save").button("Cancel"), &entity, \|this, e, cx\| ..)` | a sheet on `this_window` with buttons (`.modal()` on the alert shows it on its own over every window instead, with no window needed); `e.button` is the one pressed (0 is the first added), `e.suppressed` whether its checkbox was ticked; always called. A sheet panics with no window open |
| `cx.menus(vec![Menu..])` | replaces the menu bar (default: app, edit, window) |
| `cx.menus_from(&entity, f)` | replaces the menu bar with what `f(&entity, cx) -> Vec<Menu>` builds, and builds it again with the new code after each `coffee dev` patch; `f` is a fn or a closure that captures nothing |
| `cx.context_menu(Menu)` | pops up a menu at the pointer after the handler returns |
| `cx.pop_up_menu(Menu, anchor: Rect, selected: Option<usize>)` | pops a menu up over a control, as a pop-up button does; see Menus |
| `cx.anchor("key") -> Option<Rect>` | where the node with that key is painted now in `this_window`, scroll applied, from any handler: the rect for `pop_up_menu` to hang on; `None` if it wasn't painted last frame |
| `cx.on_activate(&entity, \|this, cx\| ..)` | runs each time a window becomes key (including at launch) |
| `cx.on_deactivate(&entity, \|this, cx\| ..)` | runs each time a window stops being key, as when the user leaves the app |
| `cx.refresh_window(id)` | re-renders every view of one window, as `cx.refresh_windows()` does for all |
| `cx.frames() -> u64` | frames drawn since launch, across windows (an idle window draws none) |
| `cx.quit_if(still)` | asks to quit on the same clean turn, evaluating `Fn(&mut Cx) -> bool` immediately before termination; false runs no quit hooks, and ordinary user quits are unaffected; no-op on iOS |
| `cx.quit()` | asks to quit on a clean run-loop turn, as the Quit menu item does; duplicate calls before that turn ask once. Honors `on_should_quit`, `on_quit` and `quit_after`; does nothing on iOS (not available on web) |
| `cx.install_hot_update(dylib_path)` | loads a compiled app dylib in the background and swaps it into the live windows: no relaunch, no window closed, and the UI animates across the change. `impl Into<String>`, an absolute path, signed like the app; a relative one is refused under the hardened runtime. See Hot updates |
| `cx.install_hot_update_or(dylib_path, failed)` | the same install with a failure callback: `failed(reason, cx)` runs on the main thread if the build can't be loaded or another update is already loading or waiting. There is no success callback, because on success the new build has taken over the app. See Hot updates |
| `cx.hold_hot_updates(hold)` | while `true`, a loaded, ready hot update waits instead of swapping; releasing it queues the swap for the next main-queue turn (after any press, drag, resize or composition ends). Waiting counts as already loading for further installs and `coffee hot-swap`. See Hot updates |
| `cx.hot_generation() -> u64` | how many builds have run in this process: 1 at launch, 2 after the first hot update |
| `cx.hot_state() -> Option<&[u8]>` | the bytes the previous build exported before a hot update, if this launch is one; `None` in the first build |
| `cx.on_hot_export(&entity, \|this, cx\| -> Vec<u8>)` | saves that view's state before a hot update replaces this build with a new one; the new build reads the bytes with `cx.hot_state()` once its setup has run |
| `cx.on_hot_swap(&entity, \|this, cx\| ..)` | runs just before a hot update takes the app over, once nothing can delay it; every registered callback runs, except for entities that are gone |

**When a window closes:** its scrollers, fields, list items, focus, native controls and
display link go with it. Its root is released, along with every view it has shown that
no other window shows now. Entities that aren't views (your data) stay until you
`cx.release` them, which `on_window_closed` is a good place for. To keep a view past
its window's close, have another window show it by the time the close finishes: a
window opened or re-rendered in the same handler counts.

**Without a `Cx`:**

| function | does |
|---|---|
| `coffee::on_main(\|cx\| ..)` | runs on the main thread with `Cx`, right now if nothing is using it, otherwise on the next turn; for AppKit callbacks, observers and menus; panics off the main thread |
| `coffee::post(\|cx\| ..)` | the same from any thread, even before the app starts, for a `Send` closure |
| `coffee::accessory()` | runs the app with no Dock icon, app-switcher entry or menu bar (`NSApplicationActivationPolicyAccessory`); its windows work as usual. Call it before `run`: first thing in `main`, or `coffee::app!(before: \|\| coffee::accessory(), \|cx\| ..)`; later it panics |
| `coffee::unmanaged_color()` | leaves every window's layer untagged, so Coffee's sRGB numbers reach the display unmatched and a wide-gamut panel shows them more saturated; call it before opening a window |
| `coffee::quarter_pixel_pens()` | puts each glyph at the nearest quarter device pixel instead of CoreGraphics' subpixel step, so Coffee's text no longer lands exactly where AppKit's would; call it before opening a window |
| `coffee::full_line_layout()` | lays lines out at the next size above the one asked for, whose advances differ slightly at some sizes, with glyphs still drawn at the size asked for, and with a line's trailing spaces counted when it's centred or right aligned; call it before opening a window |
| `coffee::round_lengths()` | rounds every length a node sets to whole device pixels as it's built, ties toward zero, so a `.h(0.5)` rule at 1x is no rule at all, a border to at least one device pixel, and a text node's width up to a whole point; call it before opening a window |
| `coffee::saturating_alpha()` | lets translucent paint stacked in a see-through window add up in the layer's alpha, so a fill and the text on it show less of what's behind than they would composited; call it before `run` |
| `coffee::text_advance(s, size, weight, font) -> f32` | what `s` advances on one line, in points, not rounded to the pixel grid, for adding up; trailing whitespace counts for nothing; main thread only |
| `coffee::text_width(s, size, weight, font) -> f32` | how wide `s` draws on one line, in points, exactly as `text(s).size(size).weight(weight).font(font)` measures; main thread only, and callable in list item builders, which have no `Cx`. `weight` is a `u16` |
| `coffee::text_size(s, size, max_w, font) -> Size` | the size `s` takes wrapped at `max_w`, exactly as `text(s).size(size).font(font)` given that width measures; main thread only |

**Modal loops:** `runModal`, a menu's `popUpMenu` and the like don't return until they're
done, and nothing Coffee runs can happen while something holds the `Cx`. Started from a
handler, `cx.after` or `on_main`, they freeze every window until they end. Start them with
`coffee::run_loop_soon(|| ..)`, which runs on a later turn of the main run loop with the `Cx`
free, so frames keep coming in the modal loop, and use `coffee::on_main(|cx| ..)` from inside
to reach the app.

**Channels:** `let (tx, rx) = channel::<M>();` makes a channel. `rx` is a `Receiver<M>`. `tx: Sender<M>` is
`Send + Clone` and works from any thread, even before `run`. `tx.send(msg)` sends;
hand `rx` to `cx.on_message`. Once the entity it delivers to is released, or a hot update has
replaced this build of the app, `tx.send` drops what it's given and `tx.is_closed()` is `true`: a
thread that feeds the app can stop there.

**`OpenPanel`:** `OpenPanel::files()`, `::folders()` or `::any()`, then optionally
`.multiple()`, `.prompt("Add")`, `.types(&["txt", "md"])` (only those name extensions can be
picked), `.directory(path)` (the folder it opens in) and `.sheet()`.

**`SavePanel`:** `SavePanel::new()`, then optionally `.name("Untitled.txt")` (what the name field
starts with), `.types(&["txt"])` (the first extension is added to a name typed without one, and
no other is taken), `.directory(path)`, `.prompt("Export")` and `.sheet()`.

**`.sheet()`** shows the panel attached to `this_window` instead of floating on its own; the window's
input waits for it while Coffee goes on drawing, with no modal loop. Panics with no window open.

**`Alert`:** `Alert::new(title)`, then `.message(text)`, `.button(title)` once per button (the first is
the default one Return presses; none adds an "OK"; `.destructive_button(title)` adds one drawn in red), `.suppression("Don't ask again")` for a checkbox,
`.style(AlertStyle::Info | Warning | Critical)` (Warning by default), and `.modal()` to show it over every window, not as a sheet.

## Menus

```rust
cx.menus(vec![
    Menu::app(),                                                    // About, Hide, Quit…
    Menu::new("File").item("Open…", "cmd-o", &root, |this: &mut App, _, cx| this.open(cx))
                     .separator()
                     .submenu(Menu::new("Recent").item("a.txt", "", &root, |this: &mut App, _, _| this.open_recent(0))),
    Menu::edit(),                                                   // Undo/Redo/Cut/Copy/Paste/Select All → focused field
    Menu::window(),                                                 // Minimize, Zoom, Close
]);
// context menu, from a handler:
row().on_right_click(move |_: &mut App, _, cx| {
    cx.context_menu(Menu::new("").action("Delete", move |this: &mut App, _, _| this.delete(i)));
})
```

The stock menus are `Menu::app()` (About, Services, Hide, Hide Others, Show All, Quit),
`Menu::file()` (New Tab ⌘T, greyed out unless something answers `newWindowForTab:`, and Close ⌘W), `Menu::edit()` (Undo, Redo, Cut, Copy, Paste, Paste and Match Style,
Delete, Select All, for the focused field), `Menu::window()` (Minimize, Zoom, Close unless File
has it, Bring All to Front, and AppKit's window list) and `Menu::help()` ("App Help" ⌘? and the
menu search field). `.windows_list()` and `.help_search()` give a menu of your own rows the same role, so AppKit keeps its window list in a Window menu built from a table, and puts its search field in a Help menu built from one. A window opened `.hidden()` is in that list too, when the menu opens or `coffee menubar` reads it, as it would be on screen. `.rows_from(&entity, |entity, cx| Menu::new("").item(..)..)` makes a menu's rows come from a function asked each time the menu opens (File ▸ Open Recent, a Print submenu of the document's frames): the rows of the menu it returns replace the ones given, which show until then, and `coffee menubar` asks it too. `.enter_full_screen()` adds AppKit's Enter Full Screen row (⌃⌘F) to a View
menu; stock menus take more rows of your own with the same methods.

Menus built once keep the code that built them until a restart, so under `coffee dev` give them
as a function, `cx.menus_from(&root, menus)` with `fn menus(root: &Entity<App>, cx: &mut Cx) ->
Vec<Menu>`, and a patch builds them again from the new code (`cx.toolbar_from` does the same for
a toolbar). The function can't capture anything, since it's run again; reach state through the
entity.

`.item(title, chord, &entity, f)` is for the menu bar, and `""` means no shortcut. A chord is any
of the chords above, so a row can take a bare key (`"r"`), `home end pageup pagedown`, or `f1`–`f12`.
`.action(title, f)` is for context menus and pop-ups, and runs on the view that opened the menu.
`.on_close(&entity, |this, picked, cx| ..)` on a context or pop-up menu runs once when it ends, after the chosen row's action: `picked` is false for Escape, a click elsewhere or another menu opening over it. In a window that isn't on screen Escape or a click closes it the same way (the click goes no further).
`.standard(title, chord, "toggleRuler:")` sends an AppKit action up the responder chain, so AppKit
validates the row and the first responder that answers it runs it. `.services()` adds AppKit's
Services submenu (one per app; `Menu::app()` has it), `.section_header("Zoom")` adds a heading over
the rows after it, `.separator()` adds a line between rows and `.submenu(menu)` a row that opens another menu. A menu keeps its separators as you wrote them (a leading one, doubled ones, a trailing one); only a menu that loses a stock row to an earlier menu of the bar has the separators that leaves doubled or trailing tidied.

These apply to the item added just before them, in the menu bar and in context menus:

| method | effect |
|---|---|
| `.checked(&entity, \|this: &V\| bool)` | a checkmark while it's true, read each time the menu opens or the shortcut is pressed; after `.submenu(..)` it checks the submenu's row; also on `.standard(..)` rows |
| `.mark(&entity, \|this: &V\| Mark)` | the same with a third answer: `Mark::On` is the check mark, `Mark::Mixed` a dash (`NSControlStateValueMixed`: what a pop-up of several different values puts on every value in use, with no row selected), `Mark::Off` nothing; the last of `.checked(..)` and `.mark(..)` wins; kept by the pop-up button route as `.checked(..)` is (the marks are read again as the menu is shown); `coffee menu` prints a dash row as `–` after the title, a checked one as `✓` |
| `.enabled(&entity, \|this: &V\| bool)` | greyed out while it's false, read the same way (also on a `.submenu(..)` row, to grey out the whole submenu: applied as its menu opens); a disabled item's shortcut does nothing; not on `.standard(..)` rows, which AppKit enables |
| `.title(&entity, \|this: &V\| String)` | the title, read as the menu opens: "Undo Move", "Hide Rulers"; the title given to the row shows until then |
| `.visible(&entity, \|this: &V\| bool)` | the row is hidden while it's false, read the same way |
| `.icon("star")`, `.icon_file(path)`, `.icon_pixels(&pixels)` | a picture beside the row: an SF Symbol, an image file (PNG, PDF; `~/` expanded) at its own size, or `Pixels` at their size in points (`Pixels::new`'s `scale`; plain ones, see [`gpu-textures`](#images)); macOS 27 hides a menu image unless its row asks to show it, so Coffee asks for every icon (the menu is wider by the picture and a 6 pt gap) |
| `.template()` | the icon just set is a template: the menu draws it in the text colour and white when selected, from its alpha alone (SF Symbols are templates already) |
| `.alternate()` | the row is the ⌥ variant of the one before it, shown in its place while ⌥ is held; give both the same key with modifiers that tell them apart (`"cmd-w"`, `"alt-cmd-w"`), or none, when the variant gets plain ⌥ |
| `.indent(level)` | indents the row 0 to 15 steps |
| `.id("align.left")` | names the row (a `.standard(..)` row too): its handler reads it as `e.text`, so one function can serve a table of rows, and `coffee menubar` lists it as `#align.left` |

In a handler, `e.key` is the row's chord and `e.text` its id. Titles, visibility, checks and enabling
are read from your state as the menu opens, which is also when `coffee menubar` reads them; don't
rebuild the menus to change them.

`unsafe { .view(title, nsview_ptr) }` adds an item drawn by your own `NSView` (+1, Coffee takes it),
sized by its frame. Clicks in it are the view's own, so a slider or a row that toggles itself can
change things without closing the menu; reach the app from its action with `coffee::on_main`.

**Pop-up menus.** `cx.pop_up_menu(menu, anchor, selected)` pops `menu` up over a control, as a
pop-up button does: `anchor` is the control's rect in `this_window`'s points, the menu is at least as
wide, and row `selected` (an index into the rows you gave, or `None`) sits on the control, 12 points left of it as an `NSPopUpButton`'s menu does, so its titles line up with the control's. It appears
once the current turn ends without stopping the app, the way `cx.context_menu` does, and `Menu::action`
rows run on the view whose handler called it. `cx.anchor("key")` is the rect for it: where the node
with that key is painted now, scroll applied, from any handler. In a window that isn't on screen
(`.hidden()`, minimized) a menu isn't shown at all; it stays open for `coffee menu` to list and pick
from, so tests can drive it with nothing on screen (`coffee menu 3>1` picks item 1 of item 3's submenu).

`Menu::font_size(points)` draws a menu's rows in the system font at that size instead of AppKit's menu font (13), and AppKit sizes the menu from it: a pop-up button of an 11 pt control lists 11 pt rows. `coffee menu` starts its listing with a line `font N pt, W×H`: the font the open menu has and the natural size AppKit gives it, which a test can read with nothing on screen.

`Menu::as_pop_up_button()` shows a menu of `cx.pop_up_menu(menu, anchor, Some(selected))` through a real pop-up button, so AppKit sizes and places it as an `NSPopUpButton`'s menu. Rows, check marks (still yours, `Menu::checked`), headers, images, handlers and `on_close` stay the same. With `None` no row is selected and the menu hangs from the control. It has no effect on `cx.context_menu(..)`. `coffee menu` says on its first line which way the open menu went.

`coffee menubar` and `coffee menu` list one row a line: its index, its title as it stands now, `✓`
when checked, its shortcut in brackets (`[ctrl-alt-cmd-l]`), `›` for a submenu, then in parentheses
`disabled`, `hidden`, `alternate, with ⌥`, `section header`, `icon` (`icon, template`), `indent N`, and
`#id`. A hidden row of yours is listed; AppKit's own hidden rows are only counted.

## Popovers

```rust
let anchor = cx.anchor("filter").unwrap();               // where the button is painted
let id = cx.popover(Popover::new(anchor, Edge::Bottom).behavior(PopoverBehavior::Transient).size(252, 180), picker);
picker.update(cx, |p, _| p.id = Some(id));               // so a Done button can cx.close_popover(id)
cx.on_popover_closed(id, &cx.entity(), |this: &mut App, _| this.filter_open = false);
```

A popover is a real `NSPopover`, with the system's material, arrow and shadow, whose content is a
Coffee view. The view is the root of a window of its own, so it renders, takes keys and text input,
and is driven like any window. The popover shows once the current turn ends.

| item | what it does |
|---|---|
| `Popover::new(anchor: Rect, edge: Edge)` | a popover pointing at `anchor` (`cx.anchor("key")`, `cx.toolbar_item_frame(..)`), in `this_window`'s points; `Edge` is `Top Bottom Left Right`, the side of the anchor it opens on (`Bottom` hangs it below) |
| `.behavior(PopoverBehavior::..)` | `ApplicationDefined` (only `cx.close_popover` closes it), `Transient` (a click or key outside closes it; the default), `SemiTransient` (a click in the window it hangs from, outside it, closes it) |
| `.size(w, h)` | the size the view first lays out in, 320×240 unsaid |
| `cx.popover(popover, view) -> PopoverId` | shows `view` (an `Entity<V: View>`) in it, as the root of a new window; the window and the view are released when it closes, as for `cx.window` |
| `cx.close_popover(id)` | closes it; a closed `id` does nothing |
| `cx.on_popover_closed(id, &entity, \|this, cx\| ..)` | runs when it closes, by itself (a click outside) or by `close_popover`, once its window is gone |
| `cx.popover_window(id) -> Option<WindowId>` | the window whose root is the view, for `cx.window_size` and tests |

The popover is the root's size. A root with its own size (`.w(252).h(180)`) or at its content's size
(`.self_start()`, so its height is its children's) sets it, and the popover follows as the content grows
and shrinks; a root that fills, as `size_full()` does, fills the `.size(..)`. Leave the root unpainted, or
paint with alpha, to show the popover's material. Escape belongs to the view: bind `on_key("escape")` to
`cx.close_popover(id)`. A parent window closing closes its popovers. In a parent window that isn't on
screen (`.hidden()`) the popover is made, holds the view and reads back through `coffee popovers`, but
isn't shown.

A popover hanging from a `.system_menu()` panel, itself or through another popover, is part of that menu: a
click in it closes nothing and doesn't activate the app. A key goes to the text field being edited in either
one, ⌘A, ⌘C, ⌘V, ⌘X and ⌘Z included; when both are edited, the one clicked last wins. It then goes to an
`on_key` for it on the popover's focused node, and only then to the panel; that holds for the left and right
arrows that would move to the next menu bar item too. It opens with nothing focused but what your view
focuses. Escape closes the menu, except while the mouse button is held, and the popover fades out and closes with it.

On a phone the system presents it instead of an arrow: a page sheet on an iPhone, with the system's
medium and large detents, its grabber and its 24 pt corner, so a swipe down dismisses it and
`cx.on_popover_closed` hears that as any close. On an iPad it is a real popover, and `anchor` and
`.behavior(..)` mean what they mean on a Mac.

`coffee windows` lists a popover's window like any other, marked `popover N of window M`, so
`coffee --window N tree`, `click`, `type`, `key` and `shot` act on its content. `coffee popovers` lists
each open popover as AppKit has it: its window, edge, anchor, behaviour, content size, and whether it
is shown. `coffee --window N shot --composited` shows the popover's own chrome once it is on screen.

## Menu bar items

```rust
let id = cx.status_menu(
    StatusItem::new().square().symbol("bookmark", "Shelf"),
    Menu::new("")
        .item("Settings…", "cmd-,", &root, |this: &mut App, _, cx| this.settings(cx))
        .separator()
        .standard("Quit Shelf", "cmd-q", "terminate:"),
);
// later, when the menu really changes:
cx.set_status_item_menu(id, Menu::new("").item("New", "cmd-n", &root, |this: &mut App, _, cx| this.new_file(cx)));
```

A menu bar item is a native `NSStatusItem` in the system menu bar. `cx.status_menu(spec, menu)` gives
it a native `NSMenu` built from Coffee's `Menu`: rows keep their actions, shortcuts, separators,
submenus, check marks, enabling and dynamic `.title(..)` / `.visible(..)` closures, read as the menu
opens. Clicking the item opens that menu as `NSStatusItem.menu` does natively.
`cx.status_item(spec, |cx, id| view)` is the panel form: clicking toggles a borderless,
non-activating panel hosting a Coffee view of its own.

| item | what it does |
|---|---|
| `StatusItem::new()` | a menu bar item: variable length, 16×16 pt icon, transient 308×480 panel |
| `.title("12:30")`, `.tooltip("Shelf")` | compact menu bar text and its hover tooltip |
| `.symbol("bookmark", "Shelf")` | an SF Symbol template icon, with `label` as its accessibility description |
| `.symbol_value(0.4)`, `.symbol_size(14, 500)` | how much of a variable symbol is filled in, 0 to 1 (the waves of `"speaker.wave.3.fill"`), and the symbol's point size and weight, 100 to 900 (the menu bar's own unsaid) |
| `.icon_png(bytes)`, `.icon_size(w, h)`, `.template(bool)` | a PNG icon at `w`×`h` points, template-tinted by default; the last icon setter called wins |
| `.square()`, `.width(points)` | sizes the item as a square, as wide as the menu bar is tall, or to a fixed width (as wide as its icon and title unsaid) |
| `.autosave_name("Shelf.Main")` | the name macOS remembers the item's place in the menu bar by, across launches; a different one for each item |
| `.behavior(PopoverBehavior)`, `.own_key(chord)`, `.size(w, h)` | what dismisses the panel, a chord the panel's views keep, and its initial size |
| `.system_menu()` | the panel looks, sits and closes as the system's own menu bar panels do: on the menus' glass, right under the menu bar, following its `.self_start()` root's size and stopping 100 points short of the screen's height (scroll what may be taller), with the left and right arrows moving to the neighboring items. `view` builds once, at the first opening: a closed panel keeps its window and its state, frees the window's pixels, and draws nothing. Its symbol, and a native menu's item's too, dims on the displays not in use and turns into the next one `cx.set_status_item` gives it |
| `cx.status_menu(spec, menu) -> StatusItemId` | installs an item whose click opens the native `NSMenu` built from `menu`; rows use the same `Menu` methods as the menu bar (`.item`, `.standard`, `.separator`, `.submenu`, `.checked`, `.mark`, `.enabled`, `.title`, `.visible`, `.icon`, `.alternate`, `.indent`, `.id`, `.font_size`); `.action` is for context and pop-up menus only |
| `cx.set_status_item_menu(id, menu)` | replaces that item's native menu; does nothing for a removed id, and panics on an item made with `cx.status_item` (the panel form) |
| `cx.status_item(spec, \|cx, id\| view) -> StatusItemId` | installs an item whose click toggles a panel hosting the Coffee view `view` builds; create the view's entity in the closure and return it |
| `cx.open_status_item_popover(id) -> Option<WindowId>` | opens the panel (or returns its window); `close_status_item_popover(id)` and `toggle_status_item_popover(id)` drive it; a menu-form item has no panel |
| `cx.on_status_item_popover(id, &entity, \|this, open, cx\| ..)` | runs each time the panel is shown (`open` is true) and starts to go away (false), however it was closed: start and stop there the work only an open panel needs |
| `cx.status_item_popover_window(id) -> Option<WindowId>` | the Coffee window hosted in the open panel, for `cx.window_size`, `cx.driver` and `coffee --window N` |
| `cx.set_status_item(id, spec)` | makes the item what `spec` describes: icon, title, tooltip and width at once, the panel's size, keys and behavior from its next opening; does nothing for the same spec again or a removed id, and panics if `.system_menu()` is on one of the two specs only |
| `cx.set_status_item_title(id, title)`, `cx.set_status_item_tooltip(id, tooltip)` | update the menu bar button; `status_item_title(id)` and `status_item_tooltip(id)` read them back (`None` once removed) |
| `cx.status_item_is_system_installed(id) -> bool` | true when a live `NSStatusItem` is installed on the system menu bar; always false in a headless test run |
| `cx.remove_status_item(id)` | removes the item and closes its panel; `StatusItemHandle::new(id)` does the same when dropped, and `handle.id()` names it |

In a headless run (`cx.is_headless()`, such as `coffee::run_test`) no `NSStatusItem` is ever added to
the real menu bar: the title, tooltip, hosted panel window and native menu live in-process so tests can
inspect them. `coffee status-items` lists the items of a running app, whether each panel is open, its frames
and the window its content is in, which `coffee --window N tree`, `click` and `shot` act on.
`examples/statusitem` has an item of each form. On a phone a status item is never installed; the same calls do nothing.

## Toolbar

```rust
let id = cx.window(Window::new("Photos").transparent_titlebar(), root);
cx.toolbar(id, Toolbar::new()
    .flexible_space()
    .item("filter", "line.3.horizontal.decrease", "Filter", &root, |this: &mut App, _, cx| this.open_filter(cx))
    .opens_on_press()
    .selected(&root, |this: &App| this.filtered())
    .item("info", "info.circle", "Info", &root, |this: &mut App, _, _| this.info ^= true)
    .symbol_when(&root, |this: &App| this.info, "info.circle.fill"));
```

AppKit's own unified toolbar, icons only, which newer systems draw as glass with neighbouring items in
one capsule. The traffic lights line up with it. On a phone it is a `UIToolbar` under the top
safe area, with the same buttons and spaces as `UIBarButtonItem`s; it leaves out gaps, search fields and
segmented controls, and `.centered()` does nothing there.

| item | what it does |
|---|---|
| `Toolbar::new()`, `.flexible_space()`, `.space()` | a toolbar; space that pushes what follows to the trailing edge; a fixed gap |
| `.gap(width)` | an empty gap `width` points wide, drawn with no glass (a Mac only) |
| `.item(id, symbol, label, &entity, f)` | a button with that SF Symbol, running `f` on click; `label` is what VoiceOver and the overflow menu say |
| `.opens_on_press()` | the item before it runs `f` as the button goes down, as a menu button opens, and the toolbar never sees that press or its release; only in the key window |
| `.selected(&entity, \|this: &V\| bool)` | the item before it is drawn on, its glyph white on the accent colour, while true |
| `.symbol_when(&entity, \|this: &V\| bool, symbol)` | the item before it shows `symbol` instead while true |
| `.search(id, placeholder, width, &entity, f)` | a system search field; `f` runs with `e.text` on each edit, when `e.phase` is `Phase::Changed`, and on Return, when it is `Phase::Ended` (a Mac only) |
| `.segmented(id, label, &["A", "B"], &entity, \|this: &V\| usize, f)` | a segmented control showing the segment the first closure names; `f` runs with `e.value` = the index picked (a Mac only) |
| `.enabled(&entity, \|this: &V\| bool)` | the item before it, of any kind but a space, is greyed and takes no presses while false |
| `.centered()` | the item before it sits in the middle of the bar while there is room (a Mac only) |
| `cx.toolbar(id, toolbar)` | gives window `id` the toolbar, replacing any it had; looks are read again after every turn |
| `cx.toolbar_from(id, &entity, f)` | gives window `id` the toolbar `f(&entity, cx) -> Toolbar` builds, and builds it again with the new code after each `coffee dev` patch; `f` is a fn or a closure that captures nothing |
| `cx.toolbar_item_frame(id, "filter") -> Option<Rect>` | where an item is, in window points as `cx.pointer()` measures, to anchor a popover to; none before AppKit lays it out |
| `cx.focus_toolbar_search(id, "find")` | puts the keyboard in a search field and selects its text, once the bar has laid it out |
| `cx.set_toolbar_search(id, "find", "text")` | sets a search field's text without running its handler |

Call `cx.toolbar` again whenever the page changes. The window keeps its bar, and only the items that
differ come and go, without animation. An item with the same id and kind stays on screen: it takes the
new handler, label, symbol, width and looks, and a search field keeps its text and the keyboard. A
segmented control with other titles is a new one.

`coffee toolbar` lists what a window has installed and `coffee toolbar ID` presses an item, so a
button's handler can be driven with nothing on screen. `coffee toolbar find some words` types in a search
field, and `coffee toolbar scope 1` picks a segment. Giving a window an empty `cx.toolbar(id,
Toolbar::new())` takes its toolbar away, which on iOS removes the `UIToolbar` pinned under the safe
area; `coffee tap X Y` at a `cx.toolbar_item_frame(..)` point presses the item as a finger does.

## Pasteboard

`coffee::pasteboard` is the pasteboard Copy, Paste and drag and drop carry, with several types on it at
once. It isn't in the `use coffee::*` prelude: call `coffee::pasteboard::general()`.

```rust
use coffee::pasteboard::{self, Item};
let board = pasteboard::general();                       // the clipboard
board.set(&[Item::Text("Rectangle"), Item::Data("com.example.layers", &bytes), Item::Png(&png)]);
let layers = board.data("com.example.layers");           // Option<Vec<u8>>
```

| item | what it does |
|---|---|
| `pasteboard::general()` | the system clipboard; in a test run (`run_test`) a pasteboard of the run's own, so a test that cuts, copies or pastes never reads or writes what the user copied |
| `pasteboard::named("com.example.test")` | a private pasteboard called that, made if it doesn't exist; it isn't the clipboard, so a test writes and reads it without touching what the user copied |
| `pasteboard::unique()` | a private pasteboard nothing else has the name of; `release()` it when done |
| `board.set(&[Item, ..])` | replaces the contents with every item at once. `Item::Text(&str)`, `Item::Data(type_name, &[u8])` (your own type name or a system one), `Item::Png(&[u8])`, `Item::Tiff(&[u8])`, `Item::Files(&[PathBuf])` (as file URLs). Panics on an empty type name or if the pasteboard refuses |
| `board.clear()`, `board.release()` | empties it; removes a private one from the system |
| `board.types() -> Vec<String>`, `board.has(type_name) -> bool` | the type names it holds, such as `pasteboard::TEXT`, `PNG`, `TIFF`, `FILE_URL` or your own |
| `board.text() -> Option<String>`, `board.data(type_name) -> Option<Vec<u8>>`, `board.files() -> Vec<PathBuf>` | reads one type |
| `board.change_count() -> isize` | how many times the contents have been replaced: a changed count tells a paste something new was copied without reading it |

A text field's Cut, Copy and Paste use `pasteboard::general()`'s text (in a test run, the run's own pasteboard, shared by its fields and windows).

## HTTP

`coffee::http` sends requests over the system's URL loading system (`NSURLSession`) with one shared
ephemeral session: no cookies and no disk cache. It is macOS-only and isn't in the `use coffee::*`
prelude. Callbacks run on the main thread with the `Cx`.

```rust
use coffee::http::Request;
let task = Request::get("https://example.com/data")
    .header("Accept", "application/json")
    .timeout(std::time::Duration::from_secs(10))
    .send(cx, |result, cx| {
        match result {
            Ok(response) => { /* response.status, response.body, response.header("Content-Type") */ }
            Err(error) => { /* error.kind, error.message */ }
        }
    });
```

| item | what it does |
|---|---|
| `Request::get("https://…")`, `Request::post("https://…", body)` | a GET, or a POST with `body` bytes |
| `.header(name, value)` | adds an HTTP header, replacing one of the same name already set |
| `.max_bytes(limit: u64)` | refuses a larger body with `ErrorKind::Other`, both from Content-Length and while bytes arrive, for send and download |
| `.same_origin()` | refuses a redirect to a different scheme, host or effective port with `ErrorKind::Other` |
| `.timeout(Duration)` | fails with `ErrorKind::TimedOut` if no response arrives in time |
| `.send(cx, \|result, cx\| ..)` | sends the request; `done` runs on the main thread. Any HTTP status, 404 included, is `Ok(Response)`; `Err(Error)` means no response arrived. Returns a `Task` |
| `.download(path, cx, progress, done)` | streams the body to `path`, which must not exist yet (it panics with the path otherwise). `progress(f32, cx)` gets a fraction from 0.0 to 1.0, at most once per 100 ms; `done(result, cx)` gets the response when the file is written. A cancelled or failed download leaves no file at `path`. Returns a `Task` |
| `Response.status`, `Response.body` | the HTTP status code and body bytes (empty for a download) |
| `response.header(name) -> Option<&str>` | a response header, matched case-insensitively |
| `Error.kind` | `ErrorKind::Offline`, `TimedOut`, `Cancelled` or `Other` |
| `Error.message` | the system's description of the failure |
| `task.detach()` | lets the request finish when the `Task` goes out of scope |

A `Task` cancels its request when dropped: store it in your view (or call `.detach()`). Redirects
to a different scheme, host or effective port drop the `Authorization` header (never restored on a later hop). A hot update retires the old build's
callbacks: a late response or progress callback does nothing.

## JSON

`coffee::json::Value` is `Null`, `Bool(bool)`, `Number(f64)`, `String(String)`,
`Array(Vec<Value>)` or `Object(Vec<(String, Value)>)`. `Value::parse(&str) -> Result<Value, String>`
reads exactly one value, including Unicode escapes and surrogate pairs; trailing content,
non-finite numbers and more than 64 nested containers are errors. Objects retain order and
repeated keys; `get(key) -> Option<&Value>` returns the first matching entry.
`as_str() -> Option<&str>`, `as_f64() -> Option<f64>`, `as_bool() -> Option<bool>` and
`as_array() -> Option<&[Value]>` return None for another kind. `Display` writes compact,
escaped JSON (a manually constructed non-finite Number writes `null`).

## Keychain

`coffee::keychain` stores generic passwords in the user's login keychain, keyed by service and
account (no access group). It is macOS-only and isn't in the `use coffee::*` prelude. Values are
bytes and are never logged; errors are the OSStatus returned by Security.framework.

```rust
let saved = coffee::keychain::set("com.example.app", "token", &bytes);
let value = coffee::keychain::get("com.example.app", "token");   // Result<Option<Vec<u8>>, i32>
```

| item | what it does |
|---|---|
| `keychain::get(service, account) -> Result<Option<Vec<u8>>, i32>` | reads the stored bytes; `Ok(None)` when no item is stored |
| `keychain::set(service, account, value) -> Result<(), i32>` | stores `value`, replacing any existing item for that service and account |
| `keychain::delete(service, account) -> Result<(), i32>` | removes the item; deleting one that isn't there succeeds |

## Cryptography

`coffee::crypto` hashes bytes and files with SHA-256, opens AES-256-GCM sealed boxes and verifies
Ed25519 signatures through the system's CommonCrypto and Security frameworks. It is macOS-only and isn't
in the `use coffee::*` prelude. Ed25519 keys are raw 32-byte public keys and signatures are 64 bytes.

```rust
let digest = coffee::crypto::sha256(b"hello");                 // [u8; 32]
let file_digest = coffee::crypto::sha256_file(path)?;          // std::io::Result<[u8; 32]>
let plain = coffee::crypto::open_aes256_gcm(&key, &sealed);    // Option<Vec<u8>>
let valid = coffee::crypto::verify_ed25519(&public_key, message, &signature);   // bool
```

| item | what it does |
|---|---|
| `crypto::sha256(bytes) -> [u8; 32]` | the SHA-256 digest of a byte slice |
| `crypto::sha256_file(path) -> std::io::Result<[u8; 32]>` | the SHA-256 digest of a file, streamed in chunks without loading the whole file |
| `crypto::open_aes256_gcm(key, sealed) -> Option<Vec<u8>>` | opens AES-256-GCM with no additional data; `sealed` is a 12-byte nonce, the ciphertext and a 16-byte tag; `None` if shorter than 28 bytes or the tag is wrong |
| `crypto::verify_ed25519(public_key, message, signature) -> bool` | whether `signature` is a valid Ed25519 signature of `message` under the raw 32-byte `public_key` |

## WebSockets

`coffee::websocket` opens a WebSocket over the system's URL loading system (`NSURLSession`) with
one ephemeral session per socket. It is macOS-only and isn't in the `use coffee::*` prelude.
Events arrive on the main thread with the `Cx`.

```rust
use coffee::websocket::{Connect, Event};
let socket = Connect::new("wss://example.com/socket")
    .header("Authorization", "Bearer token")
    .open(cx, |event, cx| {
        match event {
            Event::Open => { /* connected */ }
            Event::Text(text) => { /* text message */ }
            Event::Binary(bytes) => { /* binary message */ }
            Event::Closed { code, reason } => { /* the server closed it */ }
            Event::Failed(failure) => { /* failure.http_status, failure.message */ }
        }
    });
socket.send_text("hello");
```

| item | what it does |
|---|---|
| `Connect::new("ws://…")` | a connection to a `ws://` or `wss://` URL; panics with the fix for any other scheme |
| `.header(name, value)` | adds a header to the upgrade request, replacing one of the same name already set |
| `.open(cx, \|event, cx\| ..)` | opens the socket and calls `on_event` on the main thread. Returns a `Socket` |
| `Event::Open` | the connection opened |
| `Event::Text(String)`, `Event::Binary(Vec<u8>)` | a text or binary message arrived, in order |
| `Event::Closed { code, reason }` | the server closed it with that code and reason; always the last event |
| `Event::Failed(Failure)` | it failed to open or was lost; always the last event. `http_status` is `Some(code)` when the server answered the upgrade with an ordinary HTTP response, such as 401, and `None` otherwise; `message` is the system's description |
| `socket.send_text(text)`, `socket.send_binary(bytes)` | queues a message; frames sent before `Open` arrives are sent in order. They never block |
| `socket.close(code, reason)` | sends a close frame; no further events arrive |

A `Socket` sends close code 1001 and releases its connection when dropped; dropping or closing it
stops all further events. The socket is also safe to drop or close from inside `on_event`, and
another socket can be opened there. Messages up to 16 MiB in size are accepted.

## Accessibility

VoiceOver sees an element for each node that is something: text, an input, a list, a symbol or image
with a `.label(..)`, a node with an `on_click` (a button, except an input, which stays a text field), a node with a `.label(..)`, and any node
you describe with `.ax(..)`, `.ax_id(..)` and the rest. An element nests in the nearest painted
ancestor that is one, so the tree VoiceOver walks follows the node tree, with frames in screen
coordinates. A control (`Button Checkbox Radio PopUpButton MenuButton Slider Incrementor
DisclosureTriangle ColorWell ComboBox Link`) is one element whose text is its label, with nothing
inside it unless you describe it; a press (`accessibilityPerformPress`) clicks that node itself if
it has an `on_click`, is enabled and isn't fully clipped. The click is at the centre of its visible
part. An `on_ax_select` takes precedence. An increment or decrement (`accessibilityPerformIncrement`, `accessibilityPerformDecrement`)
runs `on_adjust` on nodes that have one, with `e.value` 1 or -1; showing the menu (`accessibilityPerformShowMenu`,
VO-Shift-M) runs the `on_right_click` of the node or the nearest one around it, whatever is painted over it, with the
pointer at the element's centre, so `cx.context_menu(..)` opens there. Nodes without the handler don't offer the action.
A Coffee text field reports keyboard focus and accepts it (`isAccessibilityFocused`, `setAccessibilityFocused:`), an assistive app can also set its text (`setAccessibilityValue:`), which runs `on_change` like typing, and a focus move posts the focused-element change notification once assistive tech has read the window.
A node's `.tooltip(..)` is its help. Static text and inputs report their own text as the value, an input whatever handlers it has.
Text given a role of its own keeps its text: as its value with `Role::StaticText`, as its label with any other, such as
`Role::Other("AXHeading")`, unless `.label(..)` or `.ax_value(..)` says otherwise.

A native control is AppKit's own element, listed where its node is painted and nested like any other, with AppKit's role,
title, value and actions. `.label(..)`, `.ax_id(..)` and `.tooltip(..)` on the node become that element's label,
identifier and help while the node has them, and `.ax_hidden()` leaves it out. `.ax_value(..)` is text spoken for its
value (`accessibilityValueDescription`), `"25 percent"` on a slider at 0.25, beside the value, which stays the control's
own; the role and the other `.ax_…` methods do nothing on one, and an `on_right_click` around it isn't offered on it. A
`native::view` that reports several elements, or none, has no one element to say the node's words: describe those yourself.
`native::glass` is a backdrop, not a control.
A `native::secure_field` has none: it never puts what it holds in the tree, unlike a `native::field`.

| method | effect |
|---|---|
| `.ax(role)` | the role: `Role::Auto` (from the node's kind), `Button Checkbox Radio PopUpButton MenuButton TextField StaticText Image Group ScrollArea List Outline Table Row Column Cell Slider Incrementor TabGroup Toolbar SplitGroup Splitter DisclosureTriangle ScrollBar ProgressIndicator ColorWell ComboBox Link`, or `Role::Other("AXSheet")` for any other NSAccessibility name |
| `.ax_id("inspector.opacity")` | the identifier tests find it by |
| `.ax_value(v)` | the value; a number for checkboxes, radios, sliders, steppers, scroll bars, splitters and progress indicators (`1` checked), text for the rest; on a native control, the text spoken beside its own value |
| `.ax_subrole("AXOutlineRow")` | the subrole, by its NSAccessibility name |
| `.ax_level(n)` | the disclosure level of an outline row, from 0 |
| `.ax_selected(b)` | whether a row or tab is selected |
| `.ax_enabled(b)` | whether a control you draw yourself can be used (Mac). It changes neither its look nor its handlers; `.enabled()` is for native controls |
| `.ax_hidden()` | leaves the node and everything in it out |

`coffee a11y [--local]` prints the window's tree the way an external tool reads it, one element a
line and children indented under their parent: `AXCheckBox "Snap to grid" id="snap" value=0 press  608×14.5 at (16, 110.5)`
is role, label, `id=`, `value=` (quoted for text, bare for numbers), `spoken=` (the text said for the value), `help=`, `level=`,
`selected`, `focused` when a text field has the keyboard, `press` and `menu` when there is a press or a show-menu action, then size and top-left. The window's own parts (traffic lights) and hosted
AppKit views are in it. Frames are screen points from the main display's top-left, or with `--local`
from the window's top-left, which doesn't change when the window moves. `coffee a11y press ID`
presses the element with identifier ID as VoiceOver's press does.

## Styling values

| value | how to make it |
|---|---|
| colors | `rgb(0x1e1e21)` (six hex digits; panics on eight), `rgba(0x1e1e21b8)`, `Color::WHITE/BLACK/TRANSPARENT`, `c.alpha(0.5)` (multiplies alpha), `c.plus_lighter()` (added to what's under it instead of covering it); sRGB with straight alpha |
| fonts | `Font::SYSTEM` (SF Pro, the default), `Font::MONO` (SF Mono), `Font::TABULAR` (SF Pro with digits all one width, for columns of numbers, as AppKit's `monospacedDigitSystemFont`), `Font::TABULAR_SLASHED` (`TABULAR` with a slashed zero and an open four), `Font::family("Avenir Next")` (`.weight`/`.italic` pick the face), `Font::postscript("Menlo-Bold")`, `Font::file(path, face_index)` (loaded in the background, never installed, so it can't collide with installed fonts; drawn once loaded); `font.tabular()` is any of these with digits all one width |
| geometry | `pt(x, y) -> Point { x, y }`, `size(w, h) -> Size { w, h }`, `Rect::new(x, y, w, h)` with `.contains(p)`, `.intersect(&r)`, `.offset(dx, dy)`, `.is_empty()` |

`Color` has public `r`, `g`, `b` and `a` fields (0..1, straight alpha) and turns to and from a web hex string:

```rust
let accent = Color::parse_hex("#ff5500").unwrap();   // "#RRGGBB", "RRGGBB", "#RRGGBBAA" or "RRGGBBAA", either case
let picked = Color::parse_hex("#ff550080");          // half-transparent: Some
let text = accent.to_hex();                          // "#ff5500"
let faded = picked.unwrap().to_hex();                // "#ff550080"
```

`Color::parse_hex` returns `None` for anything else (a missing digit, a non-hex character). `Color::to_hex`
writes lowercase, `#rrggbb` while the alpha rounds to 255 and `#rrggbbaa` otherwise, which is the text
`native::color_well`'s `.on_change` hands a handler.

`c.plus_lighter()` makes one color add light: each channel becomes what's
under it plus the color's times its alpha, stopping at white, so black adds nothing. It goes wherever a color goes
(backgrounds, borders, text, symbols, canvas shapes), and `.opacity(..)` and transitions scale the light.
Over nothing in the window's own content it's written with the least coverage a pixel can hold (1/255), so the
window server adds it to a system material behind the content. In a `.wide_gamut()` window a sum past white isn't cut off. Alpha carries the
mode: a negative `a` means additive, whoever wrote it, so clamp an alpha you compute into a `Color` yourself at 0.
`c.alpha(k)` never changes a color's kind: it takes a `k` below 0 as 0. `to_hex` writes the strength alone. Give every stop of a gradient
the same mode, since a blend between the two passes through clear.

## A phone's edges

`Insets` is how far a window's content keeps clear of its edges, in points, as `cx.safe_area()`
returns it. It's `Copy` and `PartialEq`, with `Insets::ZERO` and `.is_empty()`.

| field | covers |
|---|---|
| `top` | the status bar and the Dynamic Island (the notch, on older phones) |
| `right`, `left` | the edge in landscape, where the island or the camera housing is |
| `bottom` | the home indicator |

`cx.keyboard_inset()` is separate, because the keyboard comes and goes: how much of the window's
bottom edge the software keyboard hides now, 0 when it is down, measured from that edge, so it
already covers the home indicator. Both are zero on a Mac, so the same code draws flush to the
edges there.

```rust
let safe = cx.safe_area();
let kb = cx.keyboard_inset();
col().size_full()
    .pt(safe.top)                                // clear the island
    .pb(if kb > 0.0 { kb } else { safe.bottom }) // clear the keyboard, or the home indicator
    .child(list(n).key("rows").grow().item_height(44.0)
        .item(|this: &App, i| text(&this.rows[i])))
```

Reading either marks the view, so it re-renders when the keyboard opens or closes, when the phone
rotates, and when they change another way. Coffee also scrolls the focused input's scroll container
up so a field the keyboard would cover stays visible; padding by `keyboard_inset()` is for content
that moves as a whole, such as a composer at the bottom of a chat.

`cx.text_scale()` is the Dynamic Type scale: 1.0 at the default text size, larger at the sizes set
in Settings > Display & Brightness or Accessibility. A view whose text should follow it multiplies by
it — `.size(13.0 * cx.text_scale())`. It's 1.0 on a Mac, so the same code draws the same size there.

**Haptic** is the tap a touch gets back. `cx.haptic(kind)` plays one, and does nothing on a Mac, so
a view calls it on both platforms.

| value | for |
|---|---|
| `Light` | a press, a toggle |
| `Medium` | a long press, a snap into place |
| `Heavy` | a drop, a hard stop |
| `Soft` | a change that isn't a control |
| `Rigid` | a wall or a limit: the end of a list, a refused drop |
| `Selection` | one step of a picker or a segmented control |
| `Success`, `Warning`, `Error` | a notification: two taps, three for an error |

## The same app on a phone

One tree, one codebase. What the platform does with each surface:

| you write | a Mac | an iPhone or iPad |
|---|---|---|
| `cx.safe_area()`, `cx.keyboard_inset()`, `cx.text_scale()` | zero, zero, 1.0 | the island, the keyboard, and the user's text size |
| `cx.haptic(..)` | nothing | the system tap |
| `Window::new("X")` | a window | the app's screen; the title, size, position, tabs, traffic lights and `.vibrancy(..)` don't apply |
| `cx.toolbar(id, Toolbar::new()..)` | an `NSToolbar` in the titlebar | a `UIToolbar` pinned under the safe area at the top, its buttons `UIBarButtonItem`s with the same symbols, without the gaps, search fields and segmented controls; `cx.toolbar(id, Toolbar::new())` removes it |
| `cx.menus(..)`, `Menu::app()` | the menu bar | no bar is drawn, but the menus are still the app's: their ⌘ shortcuts run from a hardware keyboard, and `Menu` rows are what `cx.context_menu` and `cx.pop_up_menu` show |
| `cx.status_menu(spec, menu)`, `cx.status_item(spec, view)` | an `NSStatusItem` in the menu bar, opening a native `NSMenu` or a borderless panel | no item is installed: both calls do nothing, and every question about the id answers the neutral value |
| `cx.context_menu(menu)` | an `NSMenu` at the pointer | a `UIContextMenuInteraction` menu, opened by a long press, with the same rows, checks and submenus |
| `cx.popover(popover, view)` | an `NSPopover` | a page sheet on an iPhone, with the system's medium and large detents and a grabber; a popover anchored to `anchor` on an iPad |
| `cx.pop_up_menu(menu, anchor, selected)` | a menu over the control | a `UIAlertController` action sheet |
| `cx.alert(alert, ..)` | a sheet on the window, or `.modal()` over the app | a `UIAlertController` alert |
| `cx.open_panel(..)`, `cx.save_panel(..)` | `NSOpenPanel`, `NSSavePanel` | a `UIDocumentPickerViewController` |
| `.tooltip(..)`, `.cursor(..)`, `on_hover`, `on_move` | the pointer | nothing from a finger: no tooltips, no cursor, no hover; an iPad's trackpad still sends `on_hover` and `on_move` |
| `.on_key("cmd-[", ..)` | the chord | the system Back chord, which a left-edge swipe fires too |
| `coffee shot` | the window as the GPU drew it | the screen as the hardware composites it, Dynamic Island and keyboard included |

## Images

- **`cx.set_image_cache_budget(bytes: usize)`** (macOS and iOS): soft budget for decoded images
  and symbols across all windows (default 256 MiB). At the end of a painted frame over budget,
  Coffee evicts the least recently drawn sizes toward 90% of the budget, keeping this frame's and
  the previous frame's sizes even at zero. Your own `Pixels` don't count.
- **`cx.image_stand_in(new: &Path, old: &Path)`** (macOS and iOS): until the image file `new` is
  decoded, images of it draw `old`, if that is decoded. For a file that replaces one on screen.

- **`image_size(path) -> Option<(u32, u32)>`:** pixel size from the file header,
  without decoding.
- **`Cursor::image(&pixels, hotspot) -> Cursor`:** a mouse cursor drawn from your pixels (premultiplied BGRA,
  `scale` pixels per point, so a 64 pixel image at 2x is a 32 point cursor), `hotspot` a `pt(x, y)` in points
  from its top-left that sits on the pointer. Made once per `Pixels` and hotspot and kept for the life of the
  app, so calling it in `render` is a lookup; main thread only. Use it like any `Cursor`: `.cursor(c)`.
- **`Pixels::new(w, h, scale, bgra)`:** your own pixels, premultiplied BGRA8. `scale`
  is pixels per point. Show them with `image(&pixels)`. Clones are cheap. The bytes go
  into a GPU texture on the calling thread and are freed, so make big ones off the main
  thread (in `cx.spawn`'s work); `.data()` copies them back out. Two are `==` when
  they're clones of one `Pixels::new`, so a render can tell whether a picture changed.
  `.width()` and `.height()` are in pixels, `.scale()` is pixels per point, and `.id()` names the
  `Pixels::new` its clones share.
- **`Pixels::symbol(name, point_size, weight) -> Option<Pixels>`:** an SF Symbol as black pixels at 2x, AppKit's padding included, `weight` 100 to 900 as for `symbol(..)`'s; `None` for a name that is no symbol. For a menu row's `icon_pixels(&p).template()` when the picture has to be a size of your own (draw it into a square of your own size first).
- **`Pixels::p3(w, h, scale, bgra)`:** the same for Display-P3 pixels (`.is_p3()` says which). Where the window's
  layer is tagged sRGB, which is the default, what's outside sRGB clips. To show true P3 next to correct sRGB,
  open the window with `.wide_gamut()`; what Coffee draws from sRGB numbers looks the same there. In a window of
  `coffee::unmanaged_color()` the pixels reach the display as they are.
  A `Color` channel above 1 (a colour outside sRGB, written in sRGB numbers) keeps its value in a `.wide_gamut()`
  window and is clipped after blending in a default one.
- **`pixels.update(x, y, w, h, bgra)`:** replaces that rect of the pixels (in their own pixels from the top-left,
  `w * h * 4` bytes of BGRA, rows `w` apart) without making a texture, and every window showing them draws the
  change, even one whose scene is otherwise the same. It waits (up to 100 ms) for the frames the GPU is still
  drawing, so none shows it half done: call it from the main thread. A rect outside the pixels, or the wrong
  number of bytes, panics.

With the `gpu-textures` [feature](#cargo-features):

- **`Pixels::astc4x4(w, h, scale, blocks)`:** your own pixels already compressed to ASTC 4x4 LDR, `ceil(w / 4) *
  ceil(h / 4)` blocks of 16 bytes encoded from premultiplied sRGB. The bytes are borrowed, there is nothing to
  decode, and the texture takes a third of the memory of `new`'s. `.update()` and `.data()` panic on it.
  **`Pixels::supports_astc() -> bool`** says whether the GPU samples it: every Apple GPU, no Intel Mac, no browser.
- **`pixels.bytes()`:** the memory the texture takes, Metal's padding included, for a cache with a budget.
- **`pixels.part(x, y, w, h)`:** that rect of the pixels (in their own pixels from the top-left) as `Pixels` of its
  own over the same texture, for many small pictures packed into one: it costs no upload and no memory, and
  scaled up it never blends into its neighbours. Two are `==` when they're the same rect of one `Pixels::new`.
  `.id()` and `.bytes()` are the whole's; `.update()` and `.data()` panic on a part. A rect outside the pixels
  panics.
- **`pixels.sized(w, h)`:** the same pixels as `Pixels` that say they are `w`×`h`, so they lay out, `.fill()` and
  `.contain()` as an image of that size. A 64 px copy sized as its picture covers exactly what the picture will,
  so the swap moves nothing.

`Cursor::image` and a menu row's `.icon_pixels(..)` take plain pixels only: given a part, a `sized` or an ASTC
picture, the cursor is the arrow and the row has no icon, and a line on stderr (the console in a browser) says so.

## Gradients

`Gradient` is a ramp of 1 to 8 stops, `(position 0..1, color)`, that fills a box: a node's (`bg_gradient`), a
rectangle's (`c.rect_gradient(r, radius, &g)`) or a path's bounds (`c.fill_gradient(&path, &g)`).

| constructor | ramp |
|---|---|
| `Gradient::linear(angle, &stops)` | along a line through the middle of the box, `angle` in degrees, 0 toward the top and 90 toward the right as CSS; the box's corners take the first and last stops |
| `Gradient::radial(&stops)` | outward from the middle, reaching the farthest corner at 1 (an ellipse, as CSS) |
| `Gradient::angular(from, &stops)` | clockwise round the middle from `from` degrees (0 is the top), once round at 1 |

`.center(x, y)` moves a radial or angular gradient's middle (fractions of the box from its top-left),
`.alpha(a)` multiplies every stop's alpha. A stop before the one ahead of it is moved up to it, two at one
position make a hard edge, and before the first and after the last the colour holds. Colours blend as
straight sRGB components (red to clear stays red), as `NSGradient` and CoreGraphics do. More than 8
stops panics: draw a longer ramp into an `image(&Pixels)`. The colour picker's saturation/brightness field is
two stacked gradients: a `stack()` with `bg_gradient(Gradient::linear(90.0, &[(0.0, WHITE), (1.0, hue)]))` and a
`.size_full()` child with `bg_gradient(Gradient::linear(180.0, &[(0.0, clear), (1.0, BLACK)]))` (recipe 23).

## Canvas

`canvas(|c, bounds| ..)` gets `c: &mut Canvas` with window coordinates, so place
shapes relative to `bounds`. Methods:

- `rect(r, color)`
- `rounded(r, radius, color)`, `rounded_curve(r, radius, curve, color)`: continuous corners unless the `_curve` form is given `Curve::Circular` (or `Curve::Layer`, the continuous corner with a layer's edge)
- `stroke_rect(r, radius, width, color)`, `stroke_rect_curve(r, radius, curve, width, color)`
- `circle(center, radius, color)`: always circular
- `line(a, b, width, color)`
- `polyline(&pts, width, color)`
- `round_polyline(&pts, width, color)`: round ends, one shape, so translucent ink stays even
- `polygon(&pts, color)`
- `rect_gradient(r, radius, &gradient)`, `rect_gradient_curve(r, radius, curve, &gradient)`: a rounded rectangle (continuous by default) filled with a `Gradient` that spans it
- `fill_gradient(&path, &gradient)`: `fill` with a `Gradient` spanning the path's bounds
- `fill(&path, color)`: the inside of a `Path`, wherever its contours wind round it, in either direction
- `fill_even_odd(&path, color)`: the same without what lies inside an even number of contours (a ring drawn as two circles)
- `stroke(&path, width, color)`: its outline, butt ends and mitered corners
- `stroke_with(&path, &Stroke, color)`: its outline with the ends, corners and dashes the `Stroke` says
- `image(&pixels, src, dst)`: the part `src` of a `Pixels` (in its own pixels from its top-left, not points) scaled into `dst` (points, edges on the device pixel grid); sampling stays inside `src`, so scaled tiles of one picture don't blend into each other. A `src` outside the pixels panics
- `image_alpha(&pixels, src, dst, opacity)`: the same drawn at `opacity`, 0 to 1
- `text(s, origin, size, color)`: in the system font at weight 400
- `text_with(s, origin, size, weight, font, color)`: the same in a font and weight of its own (`text_width` measures it); a file font that hasn't loaded draws nothing until it lands

**`Path`** is a shape outline: `Path::new()`, then `.move_to(p)`, `.line_to(p)`, `.quad_to(ctrl, p)`,
`.cubic_to(c1, c2, p)`, `.arc(center, radius, start, sweep)` (radians, 0 pointing right, positive
clockwise on screen; a line joins the pen to the arc's start), `.continuous_rounded_rect(rect, radius)` (a closed
subpath with continuous corners, the shape a rounded box draws; a stroke of it has both edges offset
from that outline, which a node's `border` does not) and `.close()`. Each takes `&mut self`
and returns it, so they chain on a `let mut path` and in the one expression handed to `c.fill(..)`.
`.clear()` keeps the memory for the next frame, `.is_empty()` says whether anything is in it. A
segment drawn before any `move_to` panics, as does a coordinate that isn't finite. After `.close()` the
next segment starts a new subpath where the last began, as in CoreGraphics.

**`Stroke::new(width)`** draws a solid line, then `.cap(Cap::Butt | Round | Square)`,
`.join(Join::Miter | Round | Bevel)`, `.miter_limit(n)` (in line widths, default 10: past it a
corner is cut flat) and `.dash(&[on, off, ..], phase)` (up to eight lengths; an odd count repeats,
so `&[3.0]` is 3 on and 3 off; the phase says how far into the pattern the path starts). A
zero-length piece (a dash of 0 under a round cap) is a dot.

Paths are anti-aliased by the area they cover in each pixel, as CoreGraphics does, so a 1 pt line at
a fractional position, or a rotated outline, has the same levels as AppKit's. For a crisp 1 px line,
put its coordinates on the pixel grid, an `n + 0.5` for a 1 px stroke: `c.stroke_rect` and
`c.rect` snap for you, a path doesn't.

## Testing in process

`coffee::run_test(setup, scenario) -> !` is `coffee::run` for a test binary with its own `main`
(`[[test]] harness = false`, so `cargo test` runs it): windows open hidden and never take focus, the app
has no Dock icon, `scenario(cx)` runs once `setup` is done and the first frames are drawn, and the
process exits 0 when it returns or 101 on a panic. In it, `cx.driver(window)` does what the `coffee`
CLI does to a running app without the socket, and finishes each action, with its frames and the
callbacks it caused, before it returns:

| method | does |
|---|---|
| `click(x, y)`, `double_click`, `right_click`, `move_to` | pointer input in window points; on a hosted AppKit control, a real click it tracks |
| `key("cmd-f")`, `type_text(s)`, `type_into("key", s)` | a key press (the menu bar's shortcuts first), typing into the focused field, or into the keyed one |
| `drag(from, to, steps)` | press, `steps` moves with a frame after each, release, through Coffee's input |
| `mouse_down(at)`, `mouse_move(to)`, `mouse_up(at)` | `drag` in parts: the left button goes down at `at` and stays down, each `mouse_move` is a drag move with a frame after it, `mouse_up` lets go and settles; what a test reads between them (a node's `.active(..)` look after `settle`, a handler's log) or presses (`key`) is what a hand holding the button meets. The events carry the modifiers `mods` holds when each is sent. Panics on `mouse_move`/`mouse_up` with nothing down and on a second `mouse_down`. Not for a hosted AppKit control |
| `middle_drag(from, to, steps)` | `drag` with the middle button: reaches `on_middle_drag` only |
| `scroll(at, delta, fling)`, `pinch(at, scale)` | a trackpad swipe or pinch as the CLI sends it, to whatever takes it: a scroll container, a node with `on_wheel` or `on_pinch`; frames run until it has stopped |
| `tree(depth)`, `hit(x, y)`, `a11y()` | what `coffee tree`, `hit` and `a11y --local` print |
| `shot(path)`, `pixels() -> Shot`, `pixels_wide() -> Option<WideShot>` | the window as the GPU drew it, as a PNG or as BGRA bytes; for a `.wide_gamut()` window `pixels_wide` is what its float16 layer holds (premultiplied extended-sRGB RGBA floats, a colour outside sRGB outside 0 to 1), `None` for any other |
| `perf(n, Drive::Render \| Scroll(key) \| Wheel(key) \| Pinch(key))` | `n` frames, each after a re-render, a scroll, or a wheel or pinch event at the keyed node's center, and `coffee perf`'s report |
| `settle()`, `frames_drawn()` | runs the background results (`cx.spawn`) and channel messages that have arrived, and draws frames until nothing asks for another (a result still being computed lands on a later `settle`: poll with a short sleep); a spinner doesn't count: it never stops; frames the window has drawn, so a test can assert an idle window draws none |
| `command("menubar View")` | any CLI command that answers at once, with its output; not `drag`, `scroll`, `pinch`, `drop`, `replay`, `record`, which play out over time |
| `cx()`, `window()` | the `Cx`, for what the driver doesn't do (`cx.new`, `cx.scroll_offset("key")`); the window |
| `anchor(key)`, `is_focused(key)` | `cx.anchor` and `cx.is_focused` in the driven window; `cx()` reads the key window, or failing that the newest, which is another window when several are open |
| `keyboard()` | a driver for the window the keyboard goes to (`cx.key_window()`): `d.keyboard().key("cmd-f")` is a key pressed on the keyboard, whichever window `d` drives; the window an `activate_window` made key (in a test run nothing else is key); panics when none is |

A window that isn't on screen gets no display-link ticks, so the driver draws its frames itself, one
after another on a clock of its own: gestures play out the same each run, and `perf(n, ..)` is n frames.
`coffee perf --frames N` does the same on a hidden window, and takes `--wheel KEY` and `--pinch KEY`
beside `--scroll KEY`. `coffee shot --composited` works on a window that was never on screen: the app may
read its own windows from the window server, titlebar, traffic lights and corners included.

```rust
fn main() {
    coffee::run_test(
        |cx| { let app = cx.new(App::default()); cx.window(Window::new("t").size(400, 300), app); },
        |cx| {
            let mut d = cx.driver(cx.windows()[0]);
            d.click(30.0, 55.0);
            assert!(d.tree(None).contains("count 1"));
        },
    )
}
```

## Hot updates

A release app installs a new build into the process already running: no relaunch, no window closed,
and the UI moves across the change — matched nodes glide and spring to their new layout and style,
new content fades in, removed content dissolves out. The build is `<Name>.hot.dylib`, made by
`coffee build --release --hot`. To download, verify and install one from a feed, use
[`coffee_update`](#updates). macOS only.

```
impl Cx {
    pub fn hot_state(&self) -> Option<&[u8]>
    pub fn hot_generation(&self) -> u64
    pub fn on_hot_export<V: 'static>(&mut self, entity: &Entity<V>, f: impl Fn(&mut V, &mut Cx) -> Vec<u8> + 'static)
    pub fn on_hot_swap<V: 'static>(&mut self, entity: &Entity<V>, f: impl Fn(&mut V, &mut Cx) + 'static)
    pub fn install_hot_update(&mut self, dylib_path: impl Into<String>)
    pub fn install_hot_update_or(&mut self, dylib_path: impl Into<String>, failed: impl FnOnce(String, &mut Cx) + 'static)
    pub fn hold_hot_updates(&mut self, hold: bool)
}
```

An app keeps its state across the swap by exporting it in the build that is going away and reading it
in the one arriving:

```rust
coffee::app!(|cx| {
    let doc = cx.new(Doc::open("~/Notes"));
    if let Some(bytes) = cx.hot_state().map(<[u8]>::to_vec) {
        doc.update(cx, |this, _| this.from_bytes(&bytes));       // this launch is a hot update
    }
    cx.on_hot_export(&doc, |this: &mut Doc, _cx| this.to_bytes());   // what the next build gets
    cx.window(Window::new("Notes").size(900, 700), doc);
});
```

- `install_hot_update` loads the payload on a background queue and swaps it in on the next quiet
  turn of the main thread: no button held, no scroll coasting, no IME composing. It returns before
  the swap; `cx.hot_generation()` is how a test knows the new build is in.
- `install_hot_update_or` takes `failed(reason, cx)` and runs it on the main thread with the
  reason if the build can't be loaded, or if another update is already loading or waiting. There is
  no success callback: on success the new build has taken over the app. `install_hot_update` is the
  same call with a callback that prints the failure to stderr.
- `hold_hot_updates(true)` keeps a loaded, ready update waiting;
  `hold_hot_updates(false)` takes it and queues the swap for the next main-queue turn, so the swap
  never happens inside the release call. The quiet-input check still applies after release, and
  holding again before the queued swap runs makes it wait again. A waiting build counts as already
  loading for `install_hot_update`, `install_hot_update_or` and `coffee hot-swap`.
- `on_hot_swap` runs in the old build at the very start of the swap, on the main thread, after every
  hold and quiet-input wait has ended. It's the place to start a clock on the new build. It doesn't
  run if the build can't be loaded.
- Windows, scroll offsets, caret and selection are kept by the framework. A window's class is
  upgraded in place, so the window server never sees a new window.
- The old build's entities are dropped in the swap, so their `Drop` code runs, and what it held is
  freed. A timer, result or message of the old build that comes later does nothing. A thread the app
  started itself runs on: have it return when its `Sender` says `is_closed()`.
- An update that changes `Info.plist`, entitlements or `Assets.car` can't ride in a dylib: the
  `.app` is replaced on disk and the process relaunches, hidden or occluded, which is the one case
  the user can see.
- `coffee build --release --hot` writes both the `.app` and the dylib, so a cold launch runs the
  same code a hot install does. [ship.md](ship.md#in-app-updates) has the whole flow.

## Updates

The `instant-coffee-update` package (`use coffee_update::*`) checks a signed release manifest,
downloads a newer build and installs it in a quiet moment. macOS only. [ship.md](ship.md#in-app-updates)
has the setup and the release steps.

```rust
let updates = Updater::new(Config {
    feed: "https://updates.example.com/shelf/feed",
    app: "Shelf",                                   // the manifest's app name
    public_key: "…",                                // raw 32-byte Ed25519 release key, base64
    build: 41,                                      // this build's number
}, cx);
```

| item | what it does |
|---|---|
| `Updater::new(config, cx) -> Entity<Updater>` | creates the update state |
| `state(&self) -> &State` | `Idle`, `Checking`, `UpToDate`, `Available(Release)`, `Downloading { release, progress }`, `Ready(Release)`, `Installing(Release)`, `Failed(String)` or `RolledBack { build }`; a `Release` has `version`, `build`, `notes` (`Note { heading, items }`) and `needs_restart` |
| `refused(&self) -> bool` | whether the last `Failed` was a downloaded update that didn't pass its checks, not a failed check or download |
| `set_channel(&mut self, channel, cx)` | sets `X-Channel`; `"stable"` by default |
| `authorize(&mut self, f)` | sets the `f(&mut Cx, Box<dyn FnOnce(Option<String>, &mut Cx)>)` asked for the bearer token before each request, on the main thread |
| `check_every(&mut self, every, cx)` | checks now and then every `Option<Duration>`; `None` stops checking |
| `check(&mut self, cx)`, `download(&mut self, cx)`, `install(&mut self, cx)` | checks the feed, downloads the update, or installs the downloaded update when the app isn't busy |
| `install_at_next_launch(&mut self, cx)` | leaves the downloaded update to be installed by restarting, the next time the app launches; `Ready` stays, with `needs_restart` true, and `install` still installs it now |
| `set_busy(&mut self, busy, cx)` | while busy, no update is swapped in and the app isn't restarted for one |
| `healthy(&mut self, cx)` | the app calls this once it is really working; a new build that never does is rolled back |

- It needs a bundled app with a bundle identifier and a Team ID. A bare binary reports `Failed`; an app
  with no Team ID runs, but refuses every update. It works in `~/Library/Application Support/<bundle id>/Updates`.
- A check while one is running, or while an update is downloading, ready, installing or on trial, does nothing.
- A scheduled check that fails keeps the previous state; `check()` that fails shows `Failed`.
- `check_every` holds one timer. `None` stops it; a zero duration checks once.

**Busy.** Call `set_busy(true, cx)` for the whole of any work that must not be cut in half (recording, saving,
an export), then `set_busy(false, cx)`. It holds hot installs and restarts. A restart goes through `cx.quit()`:
a veto leaves the update `Ready` and the bundle untouched. `Updater::on_restart(f)` asks `f(&mut Cx) -> bool`
once more as the app is about to quit for an update; `false` keeps the update `Ready`. It doesn't affect user
quits or hot installs.

**When it can't be done live.** A verified update that can't be loaded into the running app (or finds
another hot update already loading) leaves the app untouched and stays `Ready` with `needs_restart`
true. The app doesn't quit for it: `install` then restarts into it, and otherwise the next launch
installs it by restarting once. `install_at_next_launch` asks for the same thing. So does quitting
while a restart update is held by `set_busy`. At that launch the staged files and signatures are
checked again; `set_busy` and `on_restart` can still postpone the restart, and a build that fails
its trial is rolled back and never offered again. An update that no longer passes is dropped and
reported as `Failed`. A release that changes `Info.plist` (other than its two version keys and `CoffeeVersion`), the
entitlements, an `.icns` or `Assets.car` in `Contents/Resources` compared with the installed app is
always a restart one, whatever its manifest says: the system reads those only at launch.

`Updater::on_available(f)` calls `f(&mut Cx)` when a scheduled check, not `check()`, finds a newer release.

The bundle zip holds one top-level `.app` with the running app's bundle id, whose numeric `CFBundleVersion` is
the manifest's build and the new build's `Config::build` (the CLI's default for that key is the package version, so
set it in your `info-plist`). Hashes and code signatures are checked for both files, and the certificate has to
belong to the running app's Team ID. An installed app that is already this build or newer is never replaced.

**Health and rollback.** The new build must create its `Updater`, first in `coffee::app!`, and call `healthy(cx)`
once its state is restored and its first frame is drawn. A build that crashes, or doesn't report within 30
seconds, is rolled back: the previous build runs again and its state is `RolledBack { build }`. The failed build is
never offered again. Time spent waiting for a quiet moment or while busy doesn't count, and a user quitting isn't a
failure. Exported state (`on_hot_export`) must be enough to draw the first frame without a network request.
A failed replacement on disk keeps the old bundle and reports `Failed` while the app keeps running.

**If a new build can't start at all** after a power loss, open the previous `.app` by hand. It's in the hidden
folder `.coffee-update-<bundle id>-…` next to the installed app (Cmd-Shift-period shows hidden files). It puts itself
back and reports the rollback.

**Feed.** GET `Config::feed` with `Accept: application/json`, `X-App-Build`, `X-macOS-Version`,
`X-Channel`, and `Authorization: Bearer <token>` when the main-thread authorization callback supplies
one (called before every request). A 404 or no `update.manifest` asset means `UpToDate`; other non-200
feed responses use the JSON `message` when available. The JSON is `{"assets":[{"name":"…","url":"…"}]}`;
other fields are ignored. Feed and asset URLs must be HTTPS and have identical scheme, host and
effective port; HTTP is permitted only for `localhost` / `127.0.0.1`. Redirects may not leave that
origin. Feed and manifest bodies are limited to 1 MiB while arriving; downloads are capped at their
signed sizes and a different size/hash is refused.

**Signed manifest.** UTF-8, first line `coffee-update 1`, second line `signature BASE64` (64 bytes).
Everything after the second newline is the Ed25519-signed body, verified before parsing it. Required
single fields: `app NAME`, `channel NAME`, `version TEXT`, `build N`, `bundle FILENAME SHA256HEX SIZE`,
`needs-restart yes|no`. Optional single fields: `minimum-macos X[.Y[.Z]]`,
`hot FILENAME SHA256HEX SIZE`. Repeatable notes: `heading TEXT`, then its `item TEXT` lines.
Unknown/repeated keys, missing fields, invalid values, foreign app/channel and a newer minimum macOS
are refused. Filenames contain only ASCII letters, digits, `.`, `_`, `-` and are neither `.` nor `..`.
Builds no higher than the current one, or recorded as failed, mean `UpToDate`. No hot file implies restart.

**Signing tool.** `cargo install instant-coffee-update` installs `coffee-update-sign`.

| command | does |
|---|---|
| `coffee-update-sign keygen <private-key-file>` | creates an Ed25519 key file with mode 0600, never overwriting one, and prints its base64 public key |
| `coffee-update-sign public-key <private-key-file>` | prints the base64 public key of an existing key file |
| `coffee-update-sign manifest --key <file> --app NAME --channel NAME --version TEXT --build N [--minimum-macos X.Y.Z] [--hot <dylib>] --bundle <zip> [--needs-restart] [--notes <file>] --out <manifest>` | hashes the files, writes and signs the manifest, and checks it as the app will |

A notes file holds `heading TEXT` and `item TEXT` lines; blank lines are ignored. Keep the private key offline and
out of the app.

## Settings window

The `instant-coffee-settings` package (`use coffee_settings::{Page, Row, Section, Settings, User, tint}`) draws a
settings window with a sidebar, search, back and forward, and native controls. macOS only. Below, `S` is the state
type and `state` an `&Entity<S>`. [ship.md](ship.md#a-settings-window) has a complete program.

| `Settings` | does |
|---|---|
| `Settings::new(title)` | a settings window; the title identifies it, so there is one window per title |
| `.user(state, \|s: &Entity<S>, cx\| User)` | the person at the top of the sidebar |
| `.page(Page)` | adds a sidebar page |
| `.gap()` | the next page starts a new sidebar group |
| `.subpage(Page)` | a page not in the sidebar, reached by `Row::link` or the user row |
| `.on_page(state, \|s: &mut S, id: &str, cx\| ..)` | runs when the window moves to another page, not when it opens |
| `.on_key(chord, state, \|s: &mut S, cx\| ..)` | a key anywhere in the window, except while a native text field has focus; the window's own keys win |
| `.activate(bool)` | whether the window takes focus as it opens |
| `.show(cx) -> WindowId` | opens the window, or brings the open one forward |
| `.show_page(id, cx) -> WindowId` | the same, on that page |

| `User`, `Page`, `Section` | does |
|---|---|
| `User::new(name)`, `.detail(s)`, `.picture(path)`, `.symbol(name)`, `.page(id)` | the name, a second line, an image file or SF Symbol instead of the initials, and the page a click opens |
| `Page::new(id, title, symbol, tint, state, \|s: &Entity<S>, cx: &mut Cx\| -> Vec<Section<S>>)` | a page of sections |
| `Page::custom(id, title, symbol, tint, state, \|s: &Entity<S>, cx: &mut Cx\| -> Node)` | a page your own node fills; one with a `list` is its own view, returned with `coffee::view(&entity)` |
| `.badge(state, \|s, cx\| -> Option<String>)` | short text at the right of the page's sidebar row |
| `.visible(state, \|s, cx\| -> bool)` | whether the page is shown |
| `Section::new()`, `.title(s)`, `.footer(s)`, `.row(Row)` | a card of rows, with text above and below |

| `Row` | shows | change handler |
|---|---|---|
| `Row::toggle(title, on, change)` | a switch | `\|s: &mut S, on: bool, cx\|` |
| `Row::popup(title, &[options], selected, change)` | a pop-up | `\|s: &mut S, index: usize, cx\|` |
| `Row::slider(title, value, 0.0..=1.0, change)` | a slider | `\|s: &mut S, value: f32, cx\|` |
| `Row::field(title, text, change)` | a text field; runs on every keystroke, and may repeat the same text on Return | `\|s: &mut S, text: &str, cx\|` |
| `Row::button(title, label, press)` | a push button | `\|s: &mut S, cx\|` |
| `Row::value(title, value)` | read-only text | none |
| `Row::link(title, page_id)` | a row that opens another page | none |
| `Row::custom(title, node)` | your own control at the right | the node's own |
| `Row::content(title, node)` | your own node across the whole card | the node's own |

Every `Row` takes `.subtitle(s)`, `.icon(symbol, tint)`, `.detail(s)` and `.enabled(bool)`. Tints:
`tint::GRAY BLUE GREEN ORANGE RED PURPLE PINK TEAL INDIGO YELLOW BLACK`, or any `Color`.

## Bundling

`coffee build --release` writes an Info.plist of its own keys (the executable, id, name, version, `LSMinimumSystemVersion` 14.0,
`NSHighResolutionCapable`, `NSPrincipalClass`) and signs the bundle. An app adds what is its own in
`[package.metadata.coffee]`, paths from the folder holding Cargo.toml:

```toml
[package.metadata.coffee]
name = "Example"                             # the app's name; the package name capitalized if unsaid
bundle-id = "com.example.app"
info-plist = "bundle/Info.plist"             # document types, UTIs, URL schemes, NSAccentColorName, anything else
icon = "bundle/AppIcon.icns"
assets = "bundle/Assets.xcassets"            # compiled with actool; or a built Assets.car, copied
resources = ["bundle/Fonts", "bundle/Help.pdf"]
frameworks = ["vendor/Player.framework"]     # bundled, linked and signed
link-frameworks = ["UniformTypeIdentifiers"] # system frameworks to link
link-libraries = ["z"]                       # libraries to link: -lz
min-macos = "14.0"
```

| key | what it does |
|---|---|
| `name`, `bundle-id` | as `--name` and `--bundle-id`, which win |
| `info-plist` | a property list in any format (XML, binary, JSON), read through `plutil`: its top-level keys are added to the generated ones, and replace one of the same name (`CFBundleDocumentTypes`, `CFBundleURLTypes`, `UTExportedTypeDeclarations`, `NSAccentColorName`, `LSMinimumSystemVersion`) |
| `icon` | an `.icns` file, copied into `Contents/Resources`, with `CFBundleIconFile` set to it (make one with `iconutil -c icns`) |
| `assets` | an `.xcassets` folder, or an `.icon` from Icon Composer, compiled into `Resources/Assets.car` by `xcrun actool` (needs Xcode), adding the keys it asks for, such as `CFBundleIconName` for an `AppIcon` set or an `.icon`; or a built `Assets.car`, copied. Name the accent colour with `NSAccentColorName = "AccentColor"` in the plist |
| `resources` | files and folders copied into `Contents/Resources` under their own names |
| `frameworks` | `.framework` folders copied into `Contents/Frameworks` with their symlinks, linked (`-F`, `-framework`, a run path of `@executable_path/../Frameworks`) and signed before the app |
| `link-frameworks`, `link-libraries` | system frameworks and libraries (`-lz`) given to the final link |
| `min-macos` | the deployment target and `LSMinimumSystemVersion`, 14.0 unsaid |

Keys the app's plist sets win. An unknown key, a path that isn't there, an icon that isn't `.icns` or a
plist `plutil` can't read stops the build before the long compile, naming the fix. `target/release/<Name>.app` is
the result.

Both platforms' Info.plist also gets `CoffeeVersion`, the version of Coffee in the executable. Every Coffee binary
carries the line `Made with Coffee <version> by Noah and Jace (https://instant.coffee)`; leave it in. In a browser, `mount`
puts the same line in the page as `<meta name="generator">`.

An iOS bundle is built from the same table, read by `coffee ios build`, `run` and `release`, plus these:

| key | what it does |
|---|---|
| `min-ios` | the oldest iOS the app runs on: `MinimumOSVersion` and the deployment target, 17.0 unsaid |
| `orientations` | the orientations the app allows, any of `portrait`, `upside-down`, `landscape-left`, `landscape-right`; unsaid, all four, and all but upside-down on an iPhone app |
| `device-family` | the devices it installs on: `iphone`, `ipad`, or `universal` for both (unsaid) |
| `team-id` | the Apple Developer team that signs a device build: the 10 letters and digits in `security find-identity -v -p codesigning`, `coffee ios xcode`'s `DEVELOPMENT_TEAM`, and the `--team` default |
| `provisioning-profile` | a `.mobileprovision` copied into the bundle as `embedded.mobileprovision`, instead of the newest one on this Mac that covers the bundle id |
| `entitlements` | an `.entitlements` plist naming what the app asks for beyond what every app is signed with (`aps-environment`), written over the entitlements the profile grants to sign a device build. A profile that doesn't grant one of its keys stops the build; `coffee ios xcode` hands Xcode the file, so the profile it makes does |

The generated iOS plist has the app's identity, `MinimumOSVersion`, `UIDeviceFamily`, the orientations,
`LSRequiresIPhoneOS`, `UILaunchScreen`, `CADisableMinimumFrameDurationOnPhone` (120 Hz), `UIHighRefreshRate`,
`UIViewControllerBasedStatusBarAppearance` and `UIApplicationSceneManifest`. Your
`info-plist` merges into it key by key as it does for a Mac bundle. `name`, `bundle-id`, `assets`,
`resources`, `frameworks`, `link-frameworks` and `link-libraries` mean the same on both platforms;
`assets` is compiled by `actool` for the iOS platform, and its `AppIcon` set is the app's icon (an
`icon` `.icns` is a Mac one and is left out).

## The coffee CLI

| command | does |
|---|---|
| `coffee new NAME` | a new app; `--ios` adds the iOS keys to its `Cargo.toml` and an `Assets.xcassets` with an icon |
| `coffee dev` | build, run, hot-patch on save (restarts when a type changes) |
| `coffee build --release [--bundle-id ID] [--name NAME] [--sign "Developer ID Application: …"] [--notarize PROFILE]` | a static binary in a signed `.app`, with the Info.plist keys, icon, asset catalogue, resources and frameworks the app's `[package.metadata.coffee]` names; see Bundling |
| `coffee build --release --hot` | the same `.app`, plus `<Name>.hot.dylib`, the same program for installing into a running instance; see [Hot updates](#hot-updates) |
| `coffee --version` (or `-V`) | the version of this command |
| `coffee hot-swap PATH.dylib` | installs that payload into a running app in place: no relaunch, no window closed, the UI animating across the change. A relative path is made absolute (the hardened runtime refuses relative ones); the app answers with the generation it is now running |
| `coffee ping` | is the app reachable |
| `coffee windows` | the open windows: number, title, size, frames drawn, window server number, light or dark, corner radius, which is key, and its document file, `edited` dot and `full screen` when it has them, its tab group as AppKit has it (`tabs [Untitled-, Notes*+] bar hidden`: each member's title, `*` for the group's selected one, `+` for one on screen and `-` for one that is not, and whether the group shows its tab bar), and which are a popover's or a menu bar item's panel |
| `coffee popovers` | the open popovers, read back from AppKit: window, edge, anchor, behaviour, content size, shown or not |
| `coffee status-items` | the app's menu bar items, a line each: its number, `menu`, `panel` or `system menu`, its title (or its symbol's label), its button's frame, and for a panel `closed`, `opening`, `open` or `closing`. One that isn't closed names the window its content is in, for `--window N`; live, it also has the frames of the content and of the panel around it, whether that is visible and how opaque it is, and how many event monitors it holds. Frames are in points from the main screen's top-left |
| `coffee activate` | brings the app to the front and makes the window key, even from the app the user is in, for driving an app launched over ssh (a window that isn't key takes a first click only to come forward) |
| `coffee frame [X Y W H]` | the window's frame as `cx.window_frame` reads it, or sets it as `cx.set_window_frame` does |
| `coffee appearance dark\|light\|system` | sets the app's appearance (`NSApp.appearance`), to check both looks over ssh; `system` follows the system again |
| `coffee close` | closes the window, as its red button does (an `on_should_close` that says no keeps it open) |
| `coffee cursor` | the cursor the window shows now: Coffee's (`ResizeNwse`, `Image(..)`) and AppKit's, its size in points, hotspot and a hash of its image |
| `coffee pasteboard NAME` | a `pasteboard::named(NAME)`: its change count and each type with its size. Only private pasteboards: the clipboard isn't shown |
| `coffee panels` | an open panel, a save panel and an alert built from sample options and read back from AppKit, one line each, without showing them: the check that every option reaches AppKit, for sheets only a window on screen can show |
| `coffee quit` | asks the app to quit, as Cmd-Q does (an `on_should_quit` that says no or later keeps it running) |
| `coffee tree [--depth N]` | node tree with frames, keys (`#key`), handlers (`[click]`), scroll state; every window's, without `--window` |
| `coffee hit X Y` | what's under a point, innermost first |
| `coffee move X Y` | moves the pointer (hover) |
| `coffee mods [CHORD]` | holds modifiers, as `shift` or `alt-cmd`, until the next `coffee mods` (none lets go), whichever window takes key and whatever the real keyboard holds in a test run; later `click`, `move`, `rightclick` and `scroll` carry them |
| `coffee click X Y [N]` | clicks (N=2 for a double-click); on a hosted view or native control, or any view of the app's over Coffee in the window (its frame view, titlebar, toolbar), it's a real click that AppKit tracks, so a switch toggles and a slider jumps to that spot (in a window that is not on screen there is no tracking loop to run in, so the control presses itself, `performClick:`; a pop-up is chosen with `coffee set`); on a sheet over the window (an alert, a save panel) it clicks the sheet, which is all AppKit lets take clicks while one is up |
| `coffee set KEY VALUE` | sets a keyed native control, firing its `on_change`: a switch, checkbox or radio (1/0), a slider or stepper (a value in its range), a pop-up (a row index), or a field, search field, secure field, date picker or colour well, whose text is the whole rest of the line (`coffee set name Ada Lovelace`, `coffee set due 2027-05-14`, `coffee set accent #ff5500`). A VALUE that parses as a number arrives as `e.value` and `e.text`; anything else arrives joined with spaces as `e.text` with `e.value` 0.0 |
| `coffee rightclick X Y` | right-click, which opens context menus |
| `coffee menubar [MENU [> SUB]] [N]` | the menu bar's menus, or one menu's items as they'd show if opened now (a step `[N]` names the Nth row instead of a title, for submenus whose titles repeat, as `menubar "Insert > [12] > [0]"`): computed titles, checks, shortcuts, submenus, disabled and hidden rows, alternates, icons, indentation and ids (AppKit's own hidden rows are only counted); with `N`, picks item N as a click would, so items with no shortcut can be driven |
| `coffee menu [N]` | lists the open context or pop-up menu the way `menubar` does (a pop-up also says where it went), or picks item N |
| `coffee menu close` | closes it without picking |
| `coffee sheet [N\|ok\|cancel]` | in a headless app (`run_test`) an alert or an open or save panel is not shown (a sheet makes AppKit order a window that is not on screen in, with the sheet): this lists the ones waiting, or answers the oldest: `N` presses an alert's button N, `ok` and `cancel` answer a panel (`ok` has chosen nothing) |
| `coffee menu open N` | opens item N's submenu, as the arrow keys do |
| `coffee menu in N [> M …]` | lists the rows of item N's submenu (and item M's of that, …) without opening it: no keys, so it works in a menu that is open but not shown |
| `coffee menu click N X Y` | a real click at X Y points into the view of item N (a `Menu::view` row), handed over by the menu's own tracking with the pointer moved there; `N>M` reaches item M of N's open submenu |
| `coffee toolbar [ID [TEXT]]` | the window's installed toolbar items, one a line — `{id} symbol="{sym}" label="{lbl}" selected={bool} frame={x},{y},{w},{h}`, with `value="{text}"` for a search field or `value={index}` for a segmented control in place of the symbol and `selected`, and `enabled=false` before the frame of one that is off — from the `NSToolbar` on a Mac or the `UIToolbar` on iOS, or `no toolbar`; with `ID`, invokes that item's button as a click does; `TEXT` is what to type in a search field, or the segment to pick, from 0. `cx.toolbar(id, Toolbar::new())` takes an iOS toolbar away |
| `coffee tabbar` | the window's hosted tab bar as the system has it, one line, or `no tab bar`: its rect, the chosen tab (`selected`), the item count, and `covered=no` when nothing you draw overlaps it, so a finger reaches it |
| `coffee scroll X Y DX DY [--fling]` | trackpad-style scroll; `DY -300` moves content up |
| `coffee drag X1 Y1 X2 Y2 [--steps N] [--hold MS]` | presses at the first point, moves to the second in N steps a frame apart (12), holds still MS (0), and lets go, returning once it has; through Coffee's input as `click` is, or as real AppKit events when it starts on a hosted view or one over the window, moving the pointer along with them and back after, so a slider, a view's `mouseDragged:` or one reading `NSEvent.mouseLocation` tracks it |
| `coffee drop PATH... X Y [--hold MS]` | files or folders dragged in from outside and dropped at a point, through the dragging-destination events, after hovering MS (50) so drop targets light up; reaches `on_drag_over` and `on_drop` with `e.paths` |
| `coffee pinch X Y SCALE [--steps N]` | trackpad pinch: magnify events at a point, through the real gesture path; `SCALE 1.5` zooms in by half, `0.5` out to half, in N steps (12) |
| `coffee type [--into KEY] TEXT` | types into a field; `--into` focuses `.key(KEY)` first, which selects its text, so the typing replaces it. While a hosted control has first responder, real key presses go to it |
| `coffee key CHORD` | presses and releases a key: `cmd-f`, `escape`, `down`, `shift-a`, with the text it would type; menu bar shortcuts get it first, as with a real key press. With a text input focused it takes the keyboard's route (below): the chord's editing commands run on the input, and the key reaches `on_key` only if the input took none |
| `coffee key --code N CHORD` (also with `--down`, `--repeat`, `--up`) | the key with virtual key code `N` typing the chord's character on the layout in use, as the platform names it: `key --code 6 я` is the key at the ANSI Z place on a Russian layout and reaches `on_key("z")`, `key --code 6 cmd-я` reaches `on_key("cmd-z")`; a Latin character keeps its own name (`key --code 6 y` is `y`). The press carries the name's letter as its text, not the typed one |
| `coffee key --down CHORD`, `--repeat CHORD`, `--up CHORD` | one half of a key press, to hold a key while other input goes on: `--down` is the press (`on_key`), `--repeat` an auto-repeat of a key already down (`e.repeat` true), `--up` the release (`on_key_up`; `ignored` if the key wasn't down, as it is for a key the menu bar's row took: `--down` offers the key to the menu bar first, as a real press does, and answers `handled by the menu bar`) |
| `coffee shot PATH.png` | the window as drawn, at backing scale |
| `coffee shot --composited PATH.png` | the window as the window server shows it, also for a window that was never on screen, with the app's own windows in front of it (never another app's) and what AppKit draws (materials, the toolbar's glass, traffic lights, corners and shadow edge), captured by the app itself so it needs no screen recording permission |
| `coffee diff A.png B.png [--within N]` | changed pixel count and bounding box; `--within N` lets a channel differ by up to `N` of 255 without counting as a change |
| `coffee perf [--frames N [--scroll KEY \| --wheel KEY \| --pinch KEY]]` | frame cost by phase (render, layout, paint, encode, gpu); `--frames` forces N frames, each re-rendering, or scrolling a keyed container 8 pt, or sending a node's `on_wheel` or `on_pinch` an event; a window that isn't on screen draws them one after another |
| `coffee frames` | frames drawn so far, across windows |
| `coffee a11y [--local]` | what VoiceOver sees: the window's nested accessibility tree with roles, labels, ids, values, levels and frames; see Accessibility |
| `coffee a11y press ID` | presses the element with accessibility identifier ID, as VoiceOver's press action does |
| `coffee natives` | hosted views as AppKit has them: stacking order, frames, retain counts, the key loop, first responder, and how many AppKit writes the host has made |
| `coffee images`, `coffee fonts` | image cache, font loading state, and the glyph atlas: glyphs cached and pages in use |
| `coffee record PATH` / `coffee record stop` | records input |
| `coffee record PATH.mov [--seconds N] [--fps N]` | an H.264 movie (`.mov`, or `.mp4`) of the window as `shot --composited` sees it (glass, toolbar, traffic lights, the app's own popovers and menus in front, never another app's), captured by the app on a background thread so frames go on as usual and no screen recording permission is needed; up to N fps (60), each frame stamped with when it was captured so it plays at real speed; it ends after N seconds or at `coffee record stop`, which waits for the file and says the rate it kept. The window's size when recording starts is the movie's; a resize scales into it |
| `coffee tap X Y`, `coffee longpress X Y [MS]`, `coffee swipe X1 Y1 X2 Y2 [MS]`, `coffee finger X Y`, `coffee latency [reset]` | touches, for a phone or a simulator; see [Touches](#coffee-ios) |
| `coffee replay PATH [--check]` | replays it; `--check` diffs the final frame against the one saved at record time |

**`coffee key` into a focused text input.** The input takes the chords the system's key bindings turn into editing
commands: movement, selection, deletion, paging and the Control-letter bindings with their Shift, Option, Command
and Control variants, Return, Tab, Escape, and Cmd-A, -C, -X, -V, -Z and Shift-Cmd-Z. `Driver::key` does the same.
A chord the input doesn't take goes to `on_key`, as from a keyboard. `pass_vertical_arrows()` and
`pass_backspace_at_start()` apply. `home` and `end` move the caret to the start and end of the text.

### `coffee ios`

An iOS app is the same crate as the Mac one, built for `aarch64-apple-ios-sim` or
`aarch64-apple-ios` and assembled into `<Name>.app` from a plist the CLI generates: no Xcode project, no
Swift, no storyboard. Every command below works with nothing on screen and never takes the user's
focus.

| command | does |
|---|---|
| `coffee new NAME --ios` | a new app with the iOS keys already in its `Cargo.toml` and an `Assets.xcassets` holding a 1024×1024 icon, an accent colour and a launch background |
| `coffee ios devices` | the simulators available (booted ones marked) and the connected iPhones and iPads, as `simctl` and `devicectl` report them |
| `coffee ios doctor` | everything a build, install and run needs, in the order it's needed: Xcode, both iOS SDKs, the simulator runtimes, the two Rust targets, codesigning identities, provisioning profiles, connected devices, and the project's own keys. One line each, `ok`, `warn` or `FAIL`, with the command that fixes it. Nothing is booted or installed |
| `coffee ios build [--sim [UDID\|NAME] \| --device [UDID\|NAME]] [--release] [--unsigned] [--team ID] [--sign IDENTITY] [--inspect]` | build for iOS and assemble `<Name>.app`; nothing is installed. `--device` builds for the phone and signs with a provisioning profile; `--unsigned` leaves the bundle unsigned, for something else to sign; `--inspect` keeps the inspector in a release build, which debug builds always have |
| `coffee ios run [the same options] [--open] [--foreground]` | build, boot a simulator headlessly, install and launch, and leave `coffee tree`, `tap`, `shot` and the rest pointed at it. With no simulator named it takes the booted iPhone, else the newest Pro (ProMotion and the Dynamic Island), else the newest iPhone, making `coffee-iphone` when the runtimes have no devices at all. `--open` shows Simulator.app; `--foreground` streams the app's console. On a device it installs and launches with `devicectl`. It always launches with the inspector on, so even a `--release` build it makes keeps `NSLocalNetworkUsageDescription` |
| `coffee ios dev [--sim UDID\|NAME] [--open]` | `run`, and on every save rebuild, reinstall and relaunch |
| `coffee ios release [--team ID] [--sign IDENTITY] [--out PATH] [--unsigned] [--inspect]` | the shipping build: `--release --device`, for an iPhone 12 or newer, signed, and packaged as `Payload/<Name>.app` inside an `.ipa` at `<target>/ios/<Name>.ipa`, or at `--out`. Its plist adds `UIRequiredDeviceCapabilities = ["arm64", "metal"]`; a release build has no inspector, and so no `NSLocalNetworkUsageDescription`, unless `--inspect` asks for both |
| `coffee ios xcode [--team ID] [--open]` | writes `<target>/ios-xcode/<Name>.xcodeproj`, wrapping the compiled Rust binary, the generated `Info.plist` and the compiled `Assets.car`, with `CODE_SIGN_STYLE = Automatic` and a `DEVELOPMENT_TEAM`: for a signing workflow Xcode owns, or an archive. `--open` opens it |
| `coffee ios shot [PATH.png] [--sim UDID\|NAME \| --device]` | the screen as the hardware composites it, the Dynamic Island, software keyboard, sheets and Metal all together, into `coffee-ios.png` unless named. A device's screen is the app's own `shot --composited`, sent over the inspector's TCP address |
| `coffee ios stop [--sim UDID\|NAME \| --device UDID\|NAME]` | ends the app `run` left running, and forgets the session |

Without `--team`, `coffee ios xcode` and the device commands take the team from `team-id` in
`Cargo.toml`, else from an unexpired profile covering the bundle id, else from an `Apple Development`
identity, else from a `Developer ID Application: … (TEAMID)` row in the keychain.

**A freshly plugged-in iPhone.** `coffee ios build --device` and `coffee ios run --device` sign with a
`.mobileprovision` and an `Apple Development` certificate when one on this Mac covers the bundle id. When
none does, they make `target/ios-xcode/<Name>.xcodeproj` and run `xcodebuild` against it with
`-allowProvisioningUpdates`, which registers the device and the app id with the team, makes the profile,
and builds; what it built is then installed and launched. One command takes a phone that has never been
plugged in to the app on its screen. `ASC_KEY_PATH`, `ASC_KEY_ID` and `ASC_ISSUER_ID`, when set, are
passed as `-authenticationKeyPath`, `-authenticationKeyID` and `-authenticationKeyIssuerID`, so a Mac
with no account signed into Xcode can provision with an App Store Connect API key.

A launched app records itself in `$COFFEE_HOME/ios-session` (`~/.coffee` unless set), which is what lets
`coffee tree` and the rest find it with no `--pid`.

**Touches.** On a simulator the app gets fingers: `coffee tap X Y` (a finger down and up),
`coffee longpress X Y [MS]` (held 500 ms unless said; 400 ms or more is a long press, and on Coffee's
own content it fires the node's `on_right_click`, so a `cx.context_menu` opens as a finger's long press
opens it), `coffee swipe X1 Y1 X2 Y2 [MS]` (a finger dragged across the screen over 250 ms, for an `on_drag` or a
swipe), and `coffee finger X Y`, a finger landing on the glass, which stops a coasting list dead.
Scrolling is `coffee scroll X Y DX DY`, the same trackpad-style gesture it is on a Mac.
`coffee latency` reports what a finger waited for between landing and the refresh that showed what it
did (`N touches touch to refresh p50 … p95 … max …`), and `coffee latency reset` clears the samples; it is
iOS only, and says so on a Mac. `coffee click`, `scroll`, `drag` and `pinch` work as on a Mac for
everything that isn't a touch.

**Reaching a phone.** `--tcp HOST:PORT` anywhere in a command, or `$COFFEE_TCP`, sends the request over
TCP instead of a Unix socket, and a bare port means this Mac. That's the only way into a device app: iOS
keeps its container away from this Mac, so the app opens a TCP listener when it is started with
`COFFEE_INSPECT_TCP=1` (`=PORT` for a fixed one, `=0` for the socket alone), prints
`coffee: inspector tcp <port>` for the CLI to read, and `coffee --tcp IPHONE.local:51888 tree` drives it.
`coffee ios run --device --foreground` prints the address it found.

Every command draws any pending frame before it runs, so each one sees what the last one did.
`tree` shows a list's built count; read its rows with `hit` or `shot`.

The CLI picks its target as `--pid N`, else `$COFFEE_PID`, else the `coffee dev`
app for the current package, else the iOS app `coffee ios run` left running, else the
newest app. Commands act on the window picked by `--window N` (a number from
`coffee windows`), else the key window, else the oldest open one. Release builds need
`COFFEE_INSPECT=1` for any of the commands above that talk to a running app.
`--tcp HOST:PORT` anywhere in a command, or `$COFFEE_TCP`, sends the request over TCP
instead of a Unix socket, which is the only way into a phone's app; see `coffee ios`.

Each app listens on `/tmp/coffee-<pid>.sock`, readable by its user only, and deletes it when it exits.
The next launch or CLI call removes one a crash left behind.
