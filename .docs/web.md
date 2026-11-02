# A browser app

A Coffee view compiles to WebAssembly and draws into one WebGL2 canvas. You need Rust and the `web/` folder
of a Coffee checkout. You don't need a Mac or npm. The `coffee` command isn't used: cargo builds
the app. Read [guide.md](guide.md) first.

## Run the sample

```sh
git clone https://github.com/Cafekery/Coffee && cd Coffee
rustup target add wasm32-unknown-unknown
sh scripts/web.sh serve 8080      # needs Python 3; `build` builds without serving
```

Open <http://127.0.0.1:8080/>. The site is in `target/web/`. On a Mac, `cargo run -p showcase` runs the same
view in a window. The source is [examples/showcase](https://github.com/Cafekery/Coffee/tree/main/examples/showcase).

## Your own app

One crate, built as a library for the browser and as a program for the Mac. Use the crate and the
`web/` folder from the same checkout.

`Cargo.toml`:

```toml
[package]
name = "myapp"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
instant-coffee = { path = "../Coffee/crates/coffee" }

[profile.dev.package.instant-coffee]
opt-level = 1
```

`src/app.rs`, the app:

```rust
use coffee::*;

struct Counter {
    clicks: u32,
}

impl View for Counter {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col().size_full().items_center().justify_center().gap(12)
            .bg(rgb(0x161618))
            .child(text(format!("Clicked {} times", self.clicks)).size(28))
            .child(button(text("Click")).px(12).py(6).rounded(6).bg(rgb(0x2c2c2e))
                .on_click(|this: &mut Counter, _, _| this.clicks += 1))
    }
}

pub fn setup(cx: &mut Cx) {
    let root = cx.new(Counter { clicks: 0 });
    cx.window(Window::new("Counter").size(420, 300), root);
}
```

`src/lib.rs`, the browser's entry point:

```rust
pub mod app;

#[cfg(target_arch = "wasm32")]
coffee::app!(app::setup);
```

`src/main.rs`, the Mac's:

```rust
mod app;

coffee::app!(app::setup);
```

Build the library and put it beside Coffee's page and modules:

```sh
cargo build --release --lib --target wasm32-unknown-unknown
mkdir -p site
cp ../Coffee/web/index.html ../Coffee/web/*.js site/
cp target/wasm32-unknown-unknown/release/myapp.wasm site/app.wasm
python3 -m http.server 8080 --bind 127.0.0.1 --directory site
```

A `-` in the package name is a `_` in the `.wasm` file's name. On a Mac, `coffee dev` and `cargo run` still
work.

## Put it in your own page

`index.html` is one full-window canvas. In a page of yours:

```html
<canvas id="coffee" tabindex="0" style="width: 800px; height: 600px; touch-action: none"></canvas>
<script type="module">
    import { mount } from "./coffee.js";
    const app = await mount(document.getElementById("coffee"), "./app.wasm");
</script>
```

- Size the canvas with CSS. One point is one CSS pixel, and `cx.window_size()` follows the canvas.
- `mount` needs WebGL2 and throws if the app can't start.
- Call `app.destroy()` before you remove the canvas.
- One instance draws one window into one canvas. Keep dialogs and panels in the tree.
- `mount` writes `Made with Coffee <version>…` into the page as `<meta name="generator">`. Leave it in.

## Host it

The site is static files. Serve them over HTTP or HTTPS, not `file:`, with `.wasm` as `application/wasm`
and `.js` as `text/javascript`. Deploy `app.wasm` and the `.js` files together, from the same Coffee.

## What differs

Guard what the browser doesn't have with `#[cfg(not(target_arch = "wasm32"))]`.

| | in the browser |
|---|---|
| `cmd` in a chord | ⌘ on Apple systems, Ctrl elsewhere |
| views, layout, lists, inputs, canvas, gradients, `.transition(..)`, `cx.after`, `cx.every`, `channel()` | work |
| `cx.spawn`, `cx.open_url`, `cx.context_menu`, `cx.on_quit`, `cx.haptic` and `cx.share` | don't compile |
| background work | none: the app has the page's one thread, so split long work over `cx.after` turns |
| background tabs | the browser slows timers |
| `symbol(..)` | draws nothing: use `image(..)` with a PNG or JPEG |
| `offset` | draws |
| `content_blur scale rotate spin breathe tilt_x` | don't draw |
| `native::` controls, `Menu`, `Toolbar`, `Popover`, `OpenPanel`, `SavePanel`, `Alert`, `StatusItem` | don't compile: build them from nodes |
| `pasteboard`, `http`, `websocket`, `keychain`, `crypto` | don't compile |
| `coffee dev`, `coffee tree` and the other commands, hot updates | not there: use the browser's developer tools |
| `.label("..")`, `.ax_id("..")` | the accessible name, and a `data-ax-id` attribute to find a node in tests |
