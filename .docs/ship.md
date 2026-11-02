# Shipping a Mac app

Release builds, signing, notarizing, updates and a settings window. For an iPhone see [ios.md](ios.md#release),
for a browser [web.md](web.md#host-it).

## Release build

```sh
coffee build --release
```

The result is `target/release/<Name>.app`: one static binary, signed ad hoc, for macOS 14 or later on Apple
Silicon. It runs on this Mac. To give it to others, sign and notarize it.

| option | does |
|---|---|
| `--name NAME`, `--bundle-id ID` | override the keys below |
| `--sign IDENTITY` | signs with a certificate, the hardened runtime and a timestamp |
| `--notarize PROFILE` | notarizes and staples the app; needs `--sign` |
| `--hot` | also writes `target/release/<Name>.hot.dylib`, the same build for updating a running app |

A release build has no inspector. Start it with `COFFEE_INSPECT=1` to drive and measure it:

```sh
COFFEE_INSPECT=1 target/release/Example.app/Contents/MacOS/example &
coffee perf --frames 240
```

## Bundle keys

In `Cargo.toml`, with paths from the folder holding it:

```toml
[package.metadata.coffee]
name = "Example"
bundle-id = "com.example.app"
icon = "bundle/AppIcon.icns"
info-plist = "bundle/Info.plist"
resources = ["bundle/Fonts"]
min-macos = "14.0"
```

`info-plist` is a property list whose keys are added to the ones Coffee writes, and replace them. Set the two
version keys there, with any document types and URL schemes:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
    <key>CFBundleShortVersionString</key><string>1.1</string>
    <key>CFBundleVersion</key><string>2</string>
</dict></plist>
```

Both default to the package version. The other keys (`assets`, `frameworks`, `link-frameworks`,
`link-libraries`) are in the [reference](reference.md#bundling). An unknown key or a missing file stops the build.

Every build carries the line `Made with Coffee <version> by Noah and Jace (https://instant.coffee)`. Leave it in,
and say "Made with Coffee" with that address on a public page about the app. The [license](../LICENSE) asks for no more.

## Sign and notarize

You need an Apple Developer account and a `Developer ID Application` certificate in the keychain.

```sh
security find-identity -v -p codesigning              # the exact name of your identity

# once: save the notary credentials under a profile name
xcrun notarytool store-credentials example-notary \
    --apple-id you@example.com --team-id ABCDE12345

coffee build --release \
    --sign "Developer ID Application: Example Inc (ABCDE12345)" \
    --notarize example-notary
```

`--notarize` zips the app, submits it, waits for the answer and staples the ticket. Bundled frameworks and the
`--hot` dylib are signed too.

Package the result:

```sh
ditto -c -k --keepParent target/release/Example.app Example.zip
```

## In-app updates

The `instant-coffee-update` package (`use coffee_update::*`) checks a signed feed on your server, downloads a
newer build and installs it. With a `--hot` dylib in the release, the new build takes over the running process:
same windows, no relaunch. Without one, the app restarts into it.

```toml
[dependencies]
instant-coffee = "0.1"
instant-coffee-update = "0.1"
```

Make a signing key once. Keep it offline and out of the app; ship only the public key it prints.

```sh
cargo install instant-coffee-update        # installs `coffee-update-sign`
coffee-update-sign keygen update.key       # prints the base64 public key
```

The app:

```rust
use coffee::*;
use coffee_update::{Config, State, Updater};
use std::time::Duration;

struct Example {
    page: u32,
    updates: Entity<Updater>,
}

impl View for Example {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let status = match self.updates.read(cx).state() {
            State::Available(release) => format!("Version {} is available", release.version),
            State::Downloading { progress, .. } => format!("Downloading {:.0}%", progress * 100.0),
            State::Ready(_) => "Ready to install".to_string(),
            State::Failed(reason) => reason.clone(),
            _ => "Up to date".to_string(),
        };
        col().size_full().p(20).gap(10)
            .child(text(format!("Page {}", self.page)))
            .child(text(status))
            .child(native::button("Check for Updates").key("check").on_change(|this: &mut Example, _, cx| {
                this.updates.update(cx, |u, cx| u.check(cx));
            }))
            .child(native::button("Download").key("download").on_change(|this: &mut Example, _, cx| {
                this.updates.update(cx, |u, cx| u.download(cx));
            }))
            .child(native::button("Install").key("install").on_change(|this: &mut Example, _, cx| {
                this.updates.update(cx, |u, cx| u.install(cx));
            }))
    }
}

coffee::app!(|cx| {
    let updates = Updater::new(
        Config {
            feed: "https://updates.example.com/example/feed",
            app: "Example",
            public_key: "BASE64_ED25519_PUBLIC_KEY",
            build: 2, // the bundle's CFBundleVersion
        },
        cx,
    );
    // After a hot update, the bytes the old build exported. The first is the format's version.
    let page = match cx.hot_state() {
        Some([1, page, ..]) => u32::from(*page),
        _ => 0,
    };
    let root = cx.new(Example { page, updates });
    cx.on_hot_export(&root, |this: &mut Example, _| vec![1, this.page as u8]);
    let window = cx.window(Window::new("Example").size(480, 320), root);
    cx.draw_now(window);
    updates.update(cx, |u, cx| {
        u.healthy(cx);
        u.check_every(Some(Duration::from_secs(6 * 60 * 60)), cx);
    });
});
```

Rules for the app:

- **`build` equals the bundle's `CFBundleVersion`.** Raise both for every release.
- **Create the `Updater` first, and call `healthy(cx)` once the app works:** state restored, first frame drawn.
  A new build that crashes or doesn't call it within 30 seconds is rolled back and never offered again.
- **Export what the first frame needs.** `on_hot_export` runs in the old build and `cx.hot_state()` reads its bytes
  in the new one. Version the bytes, and put no secrets in them.
- **Open the same windows in the same order.** Skip onboarding and splash windows when `cx.hot_generation() > 1`.
- **Stop what you started, in `cx.on_hot_swap(&root, |this, cx| ..)`:** hotkeys, event monitors, observers, timers,
  sockets, audio. Coffee closes its own popovers and menu bar items. Your own threads return when their
  `Sender` says `is_closed()`.
- **Hold updates during work that can't be cut** with `set_busy(true, cx)`, then `set_busy(false, cx)`.
- **Sign it.** An app without a Team ID refuses every update.

Release it:

```sh
coffee build --release --hot --sign "Developer ID Application: Example Inc (ABCDE12345)" --notarize example-notary
ditto -c -k --keepParent target/release/Example.app Example.zip
cp target/release/Example.hot.dylib .
coffee-update-sign manifest --key update.key --app Example --channel stable \
    --version 1.1 --build 2 --hot Example.hot.dylib --bundle Example.zip --out update.manifest
```

Upload the three files, and serve this from the feed URL:

```json
{"assets": [
    {"name": "update.manifest", "url": "https://updates.example.com/example/2/update.manifest"},
    {"name": "Example.hot.dylib", "url": "https://updates.example.com/example/2/Example.hot.dylib"},
    {"name": "Example.zip", "url": "https://updates.example.com/example/2/Example.zip"}
]}
```

- Every URL is HTTPS on the feed's own origin. `http://localhost` works for testing.
- A 404 from the feed means no update. Any other error may carry `{"message": "..."}` for the user.
- `--notes FILE` adds release notes, `--minimum-macos 15.0` a system requirement.
- An update restarts the app instead when it has no dylib, when you pass `--needs-restart`, or when it changes
  the icon, the entitlements or `Info.plist` beyond the version keys.

Before you publish, update an installed copy and check that the process id and windows stay, state is
kept, a held `set_busy` waits, a second update also works, and a dylib with one changed byte is refused.

The full API and formats are in the [reference](reference.md#updates).

### Hot updates without the feed

Load a `.hot.dylib` you fetched yourself with `cx.install_hot_update_or(path, |reason, cx| ..)`, and hold it with
`cx.hold_hot_updates(true)`. From a terminal, `coffee hot-swap target/release/Example.hot.dylib` installs one into the
running app. See [Hot updates](reference.md#hot-updates).

## A settings window

The `instant-coffee-settings` package (`use coffee_settings::*`) draws a settings window with a sidebar, search,
back and forward, and native controls, from pages you declare. macOS only.

```toml
[dependencies]
instant-coffee = "0.1"
instant-coffee-settings = "0.1"
```

```rust
use coffee::*;
use coffee_settings::{Page, Row, Section, Settings, User, tint};

struct Prefs {
    name: String,
    dark: bool,
    size: usize,
}

fn settings(prefs: &Entity<Prefs>) -> Settings {
    Settings::new("Settings")
        .user(prefs, |s: &Entity<Prefs>, cx: &mut Cx| User::new(&s.read(cx).name).detail("Local account").page("account"))
        .page(Page::new("general", "General", "gearshape.fill", tint::GRAY, prefs, general))
        .page(Page::new("appearance", "Appearance", "paintbrush.fill", tint::PURPLE, prefs, appearance))
        .subpage(Page::new("account", "Account", "person.fill", tint::BLUE, prefs, account))
}

fn general(_: &Entity<Prefs>, _: &mut Cx) -> Vec<Section<Prefs>> {
    vec![Section::new().row(Row::link("Account", "account"))]
}

fn appearance(prefs: &Entity<Prefs>, cx: &mut Cx) -> Vec<Section<Prefs>> {
    let s = prefs.read(cx);
    vec![Section::new().title("Window").footer("Applies to every window.")
        .row(Row::toggle("Dark mode", s.dark, |s: &mut Prefs, on, _| s.dark = on))
        .row(Row::popup("Text size", &["Small", "Medium", "Large"], s.size, |s: &mut Prefs, i, _| s.size = i))]
}

fn account(prefs: &Entity<Prefs>, cx: &mut Cx) -> Vec<Section<Prefs>> {
    let s = prefs.read(cx);
    vec![Section::new()
        .row(Row::field("Name", &s.name, |s: &mut Prefs, text, _| s.name = text.to_string()))]
}

struct Main {
    prefs: Entity<Prefs>,
}

impl View for Main {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let name = self.prefs.read(cx).name.clone();
        col().size_full().items_center().justify_center()
            .on_key("cmd-,", |this: &mut Main, _, cx| { settings(&this.prefs).show(cx); })
            .child(text(format!("Hello, {name}")))
    }
}

coffee::app!(|cx| {
    let prefs = cx.new(Prefs { name: "Ada".to_string(), dark: false, size: 1 });
    let root = cx.new(Main { prefs });
    cx.window(Window::new("Example").size(480, 320), root);
});
```

- The state is an entity of yours. A change handler edits it, and every window that reads it re-renders.
- `.show(cx)` opens the window or brings the open one forward. `.show_page("account", cx)` opens a page.
- There is one window per title. Page ids are unique, and an unknown or repeated id panics.
- A page's closure runs again for every search. Keep it cheap, and change nothing in it.
- `Page::custom` and `Row::custom` take a node of your own. Handlers on that node take `this: &mut AnyView`:
  reach your state through the entity you captured.
- Saving is yours: write the state to disk with `cx.spawn` in the change handlers, or in `cx.on_quit`.

The full API is in the [reference](reference.md#settings-window). [examples/settings](https://github.com/Cafekery/Coffee/tree/main/examples/settings) is a complete window.
