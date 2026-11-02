# An iPhone app

A Coffee iOS app is the same crate as a Mac one: the same views, nodes, handlers and keys. The
`coffee ios` commands build it, sign it, install it and package it, with no Xcode project.
Read [guide.md](guide.md) first. The full command list is in the
[reference](reference.md#coffee-ios).

## Set up

You need Xcode with an iOS SDK and a simulator runtime, and two Rust targets:

```sh
rustup target add aarch64-apple-ios-sim aarch64-apple-ios
coffee ios doctor
```

`doctor` checks Xcode, the SDKs, runtimes, Rust targets, signing identities, profiles, devices and the
project's keys, and prints the command that fixes each problem.

## Embed in UIKit

If UIKit already owns the process, including in an app extension, use `coffee::ios::embed`
instead of `coffee::run` or `coffee::app!`. Build your crate as a `staticlib` and pass your
controller's view through a C entry point on the main thread. For example, with a `Keys` view,
call `unsafe { coffee::ios::embed(host, |cx| { let root = cx.new(Keys); cx.window(Window::new("Keys"), root); }) }`
with the live `UIView *` as `*mut std::ffi::c_void`. The child follows the host's size, safe area
and appearance. The controller keeps responsibility for input to other apps, opening URLs and
presenting sheets. Coffee doesn't create a `UIWindow` or run an inspector.

Use `native::field` and `native::secure_field` for text. UIKit treats a `UITextInput` view
as a single accessibility element, so an embedded surface is a container instead and doesn't
support Coffee-drawn `input` or `editor`. Ask your own controller to present alerts, sheets,
file pickers, sharing, popovers and menus. Coffee declines these calls with a diagnostic and
runs no completion. A declined popover's id is already closed.

Open one window in each setup. The host is retained until detach. Pair each mount with `coffee::ios::detach(host)` on the main
thread, for example in `viewDidDisappear` if mounting in `viewWillAppear`. It removes only
Coffee's child, and is harmless to repeat. The next mount reuses the runtime and Metal pipelines,
not the previous window's view tree. As with `coffee::on_main`, calls during a Coffee callback
wait until the context is free.

## Start an app

```sh
coffee new myapp --ios
cd myapp
coffee ios dev
```

`--ios` writes `assets/Assets.xcassets` (a 1024×1024 icon, an accent colour, a launch background) and:

```toml
[package.metadata.coffee]
name = "Myapp"
bundle-id = "com.example.myapp"
min-ios = "17.0"
device-family = "iphone"
assets = "assets/Assets.xcassets"
```

For an existing app, add that section yourself. `coffee ios dev` boots a simulator with nothing on
screen, installs the app, and rebuilds, reinstalls and relaunches it on every save. State isn't kept.
Add `--open` to see the simulator.

## Drive it

`coffee ios dev` and `coffee ios run` remember the app they launched, so every inspector command finds it:

```sh
coffee tree --depth 3
coffee tap 196 412
coffee longpress 196 412               # 500 ms; pass milliseconds to change it
coffee swipe 10 400 300 400
coffee scroll 196 500 0 -300 --fling   # a swipe up; the list coasts
coffee type --into search "tea"
coffee ios shot /tmp/a.png             # the screen: island, keyboard and sheets included
coffee ios stop
```

## Lay out a phone screen

```rust
use coffee::*;

struct Chat {
    draft: String,
    messages: Vec<String>,
}

impl View for Chat {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let safe = cx.safe_area();
        let keyboard = cx.keyboard_inset();
        let scale = cx.text_scale();
        col().size_full().bg(rgb(0x161618))
            .pt(safe.top)
            .pb(if keyboard > 0.0 { keyboard } else { safe.bottom })
            .child(list(self.messages.len()).key("messages").grow().item_height(44)
                .item(move |this: &Chat, i| {
                    row().h(44).px(16).items_center().child(text(&this.messages[i]).size(17.0 * scale))
                }))
            .child(row().h(56).px(12).gap(8).items_center()
                .child(input(&self.draft).key("draft").placeholder("Message").grow().h(44).size(17.0 * scale)
                    .on_change(|this: &mut Chat, e, _| this.draft = e.text.to_string()))
                .child(button(text("Send")).h(44).px(14).items_center().rounded(12)
                    .on_click(|this: &mut Chat, _, cx| {
                        this.messages.push(std::mem::take(&mut this.draft));
                        cx.haptic(Haptic::Light);
                    })))
    }
}

coffee::app!(|cx| {
    let root = cx.new(Chat { draft: String::new(), messages: vec!["Hello".to_string()] });
    cx.window(Window::new("Chat"), root);
});
```

Four rules:

1. **Pad the root by `cx.safe_area()`.** `safe.top` clears the status bar and the Dynamic Island,
   `safe.bottom` the home indicator. A floating bar goes at `.bottom(safe.bottom + 10.0)`. Reading it
   re-renders the view when the phone rotates.
2. **Leave room for the keyboard with `cx.keyboard_inset()`,** 0 while it's down. Coffee already
   scrolls a focused input's scroll container so the field stays visible. Pad by the inset when the
   screen's own content has to move, as a composer does.
3. **Make touch targets at least 44 × 44 points.** Give a small label `.h(44)` and padding.
4. **Multiply text sizes by `cx.text_scale()`** so text follows the user's text size. It's 1.0 on a Mac.

A window is the app's one screen. Its title, size, position and title bar settings do nothing.

## Touch

| a finger | runs |
|---|---|
| tap | `on_click`, with `on_press` as it lands |
| long press | `on_right_click`, so `cx.context_menu(menu)` opens the system's context menu |
| drag | `on_drag` |
| two-finger pinch | `on_pinch` |
| swipe from the left edge | `on_key("cmd-[", ..)`: put it on the root to go back |

A finger has no hover: `on_hover`, `.tooltip(..)` and `.cursor(..)` do nothing for it. Don't put anything
only on hover, or only in the menu bar.

| for | call |
|---|---|
| a tap felt in the hand | `cx.haptic(Haptic::Selection)` |
| the share sheet | `cx.share("https://example.com", cx.anchor("share"))` |
| a sheet, or a popover on iPad | `cx.popover(Popover::new(cx.anchor("key").unwrap(), Edge::Bottom), view)` |
| a tab bar | `native::tab_bar(&[("Home", "house"), ("Search", "magnifyingglass")], selected)`, full width at the bottom |
| a toolbar | `cx.toolbar(id, Toolbar::new()..)` |

[The same app on a phone](reference.md#the-same-app-on-a-phone) lists what every call does on each platform.
`http`, `websocket`, `keychain`, `crypto`, hot updates and the update and settings packages are for macOS only.

## Run on a device

Plug the phone in and turn on Developer Mode.

```sh
coffee ios run --device                  # sign, install, launch
coffee ios run --device --foreground     # the same, streaming the app's console
```

- Coffee signs with a provisioning profile and an `Apple Development` certificate that cover the bundle id.
  With none on the Mac, it has Xcode register the phone and make a profile.
- With more than one team, set `team-id` in `[package.metadata.coffee]` or pass `--team`.
- With no account signed in to Xcode, set `ASC_KEY_PATH`, `ASC_KEY_ID` and `ASC_ISSUER_ID` to an App Store
  Connect API key.
- `--foreground` prints `coffee: inspector tcp <port>`. Drive the app over the network with
  `coffee --tcp 192.0.2.24:<port> tree`, or set `COFFEE_TCP` once.

## Bundle keys

In `[package.metadata.coffee]`, with paths from the folder holding `Cargo.toml`:

| key | value |
|---|---|
| `name`, `bundle-id` | the name on the home screen, the id |
| `min-ios` | the oldest iOS; `"17.0"` unsaid |
| `device-family` | `"iphone"`, `"ipad"` or `"universal"` (unsaid) |
| `orientations` | any of `"portrait"`, `"upside-down"`, `"landscape-left"`, `"landscape-right"`; unsaid, all four, and all but upside-down on an iPhone app |
| `assets` | the `.xcassets` folder with `AppIcon`, `AccentColor` and `LaunchBackground` |
| `info-plist` | a plist whose keys are added, such as `NSCameraUsageDescription` |
| `team-id` | the Apple Developer team that signs |
| `entitlements` | an `.entitlements` plist; the profile must grant its keys |
| `provisioning-profile` | a `.mobileprovision` to use instead of the newest that fits |

## Release

```sh
coffee ios release           # target/ios/<Name>.ipa, signed, no inspector
coffee ios xcode --open      # or an Xcode project around the same binary, to archive from Xcode
```

The `.ipa` is ready to upload. Before you upload, check that the bundle id, version, icon and team are
yours, and run the release build on a phone with `coffee ios run --device --release`.

[examples/mobile](https://github.com/Cafekery/Coffee/tree/main/examples/mobile) is a complete app: a feed, a card wall, native controls and a tab bar.
