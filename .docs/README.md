# Coffee

Coffee is a Rust UI framework with no third-party dependencies. One `View` in Rust runs as a native
app on macOS and iOS, drawn with Metal, and in a browser, drawn with WebGL2.

## Install

On an Apple Silicon Mac with Rust from <https://rustup.rs>:

```sh
cargo install instant-coffee        # installs the `coffee` command
rustup toolchain install nightly    # `coffee dev` needs nightly and its cranelift backend
rustup component add rustc-codegen-cranelift-preview --toolchain nightly
coffee new myapp && cd myapp && coffee dev
```

The package is `instant-coffee`; code says `use coffee::*;`. `coffee` on crates.io is an unrelated
project. In an existing crate:

```toml
[dependencies]
instant-coffee = "0.1"

[profile.dev.package.instant-coffee]
opt-level = 1
```

## A complete app

```rust
use coffee::*;

struct Counter {
    clicks: u32,
}

impl View for Counter {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col().size_full().items_center().justify_center().gap(12)
            .bg(rgb(0x161618))
            .on_key("space", |this: &mut Counter, _, _| this.clicks += 1)
            .child(text(format!("Clicked {} times", self.clicks)).size(28).bold())
            .child(button(text("Click")).px(12).py(6).rounded(6)
                .bg(rgb(0x2c2c2e)).hover(|n| n.bg(rgb(0x3a3a3c)))
                .on_click(|this: &mut Counter, _, _| this.clicks += 1))
    }
}

coffee::app!(|cx| {
    let root = cx.new(Counter { clicks: 0 });
    cx.window(Window::new("Counter").size(420, 300), root);
});
```

State lives in a struct. `render` returns a tree of nodes. Handlers get `&mut` to the view that
rendered the node, and the view re-renders after they run. Text is white and 13 pt by default and
doesn't inherit color or size from its parent.

## Check your work

```sh
coffee tree                # the running app's nodes, frames, keys and handlers
coffee shot /tmp/a.png     # the window as drawn; look at the PNG
coffee click 210 170       # drive it: click, type, key, scroll, drag, rightclick, menu
```

A change is done when you have made it happen in the running app and looked at the result.

## Ten rules

1. Change state in handlers and methods, never in `render`.
2. Put big collections in `list` or `masonry`, not in a scrolling `col()`.
3. Give every input, list, scroll container and animated node a `.key("name")`.
4. Write `this` as the view that rendered the node: a node built in `Sidebar` takes `this: &mut Sidebar`.
5. Item builders take `&V`; the handlers inside them take `&mut V`.
6. Handlers are `'static`. Capture ids and indices by `move`, not references into `self`.
7. Never block the main thread. Read files, use the network and sleep in `cx.spawn`.
8. Pass `&cx.entity()` to whatever calls the view back later: `cx.spawn`, `cx.after`, `cx.open_panel`.
9. Animate styles with `.transition(Spring::SNAPPY)`, and anything else with `cx.next_frame`, not a timer.
10. Put app-wide keys on the root node. Chords are spelled `"cmd-f"`, `"escape"`, `"enter"`.

## Where to read

| you want to | read |
|---|---|
| understand the model, structure an app, avoid mistakes | [guide.md](guide.md) |
| look up a type, method, bundle key or `coffee` command | [reference.md](reference.md) |
| copy a working screen: search, menus, drag, sheets, tables | [recipes.md](recipes.md) |
| build an iPhone or iPad app | [ios.md](ios.md) |
| build for a browser | [web.md](web.md) |
| sign, notarize, update, or add a settings window | [ship.md](ship.md) |
| read whole apps | [hello](https://github.com/Cafekery/Coffee/tree/main/examples/hello), [drawing](https://github.com/Cafekery/Coffee/tree/main/examples/drawing), [settings](https://github.com/Cafekery/Coffee/tree/main/examples/settings), [statusitem](https://github.com/Cafekery/Coffee/tree/main/examples/statusitem), [mobile](https://github.com/Cafekery/Coffee/tree/main/examples/mobile) (iOS), [showcase](https://github.com/Cafekery/Coffee/tree/main/examples/showcase) (browser) |

## Credit

On a public page about your app, say "Made with Coffee" and give <https://instant.coffee>.
Leave the line `Made with Coffee <version> by Noah and Jace (https://instant.coffee)` in your builds. See the [license](../LICENSE).
