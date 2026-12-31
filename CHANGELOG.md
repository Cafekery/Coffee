# Changelog

## 0.1.3

New:

- `rich([span("Fixed in "), span("main").mono()])` is one paragraph in several styles. Each `span` can have its own colour, size, font, weight, background, underline, strikethrough and pointer, and `e.span` in a click handler says which one was clicked.
- `list(n).item_heights(|this: &V, i| height)` gives every row its own height. Only the rows on screen are built, as with `item_height`.
- `cx.set_vibrancy(window, Some(material))` changes a Mac window's material while it is open, and `None` removes it.
- `Canvas::text_with` draws text in any font and weight.

Fixed:

- A transparent window could show old pixels under its new content after a native control left it.
- A test driver's `settle()` no longer waits forever on a window with a spinner.
- A scroll area could stop past its end and look blank when its content got shorter while it was still bouncing back.

Nothing you wrote for 0.1.2 needs to change.

## 0.1.2

`coffee dev` no longer leaves about 100 MB of object files in the app's folder the first time it runs. If yours has `coffee.*.o` and `coffee_dylib.*.o` files next to its `Cargo.toml`, you can delete them.

## 0.1.1

Fixes the README's links and picture on crates.io, and adds the nightly Rust that `coffee dev` needs to its first steps.

## 0.1.0

The first release.
