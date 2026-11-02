//! Tab 2: the lab, four sub-pages behind a `#lab-page` segmented bar.
//!
//! Page 0 is every built-in `native::*` control, page 1 every piece of system chrome, page 2 raw
//! `UIView`s of the app's own with a thousand recycling rows, and page 3 touch, keyboard, haptics,
//! pasteboard, spring and VoiceOver.

use crate::theme::{Palette, small_button};
use crate::{Barista, LAB_PAGES};
use coffee::*;

impl Barista {
    pub fn lab(&self, cx: &mut Cx, p: &Palette, safe: &Insets, kb: f32, bar_h: f32) -> Node {
        let dark = cx.is_dark();
        let scale = cx.scale_factor();
        let page = self.lab_page.min(LAB_PAGES.len() - 1);
        let subtitle = [
            "Every built-in native control",
            "Toolbar, menus, context menu, popover, alerts, document pickers and the share sheet",
            "Raw UIViews of the app's own: a page control, a text view and a thousand recycling rows",
            "Touch gestures, the keyboard's lifecycle, haptics, pasteboard, springs and VoiceOver",
        ][page];
        let body = match page {
            0 => self.controls_page(p, dark, scale),
            1 => self.chrome_page(p),
            2 => self.hosting_page(p),
            _ => self.touch_page(p, kb),
        };
        let scroll_key = if page == 3 {
            "kb-scroll"
        } else {
            "controls-scroll"
        };
        col()
            .size_full()
            .key("controls")
            .ax_id("controls")
            .label("Lab")
            .pt(safe.top)
            .child(
                col()
                    .px(16)
                    .pt(6)
                    .pb(8)
                    .gap(6)
                    .child(
                        row()
                            .items_center()
                            .gap(10)
                            .child(
                                text("Lab")
                                    .size(30)
                                    .weight(720)
                                    .color(p.text)
                                    .tracking(-0.5)
                                    .grow(),
                            )
                            .child(
                                small_button(p, "⌘K", "lab-reset")
                                    .on_click(|this: &mut Barista, _, _| this.reset_lab()),
                            ),
                    )
                    .child(text(subtitle).size(11).color(p.dim))
                    .child(
                        native::segmented(&LAB_PAGES, page)
                            .key("lab-page")
                            .ax_id("lab-page")
                            .label("Lab pages")
                            .w_full()
                            .h(32)
                            .on_change(move |this: &mut Barista, e, cx| {
                                let next = (e.value.max(0.0) as usize).min(LAB_PAGES.len() - 1);
                                if next != this.lab_page {
                                    this.open_lab_page(next);
                                    cx.scroll_to("controls-scroll", pt(0.0, 0.0), false);
                                    cx.scroll_to("kb-scroll", pt(0.0, 0.0), false);
                                    cx.haptic(Haptic::Selection);
                                }
                            }),
                    ),
            )
            .child(
                col()
                    .key(scroll_key)
                    .ax_id(scroll_key)
                    .scroll_y()
                    .grow()
                    .px(16)
                    .gap(12)
                    .pb(bar_h + kb + 16.0)
                    .child(body),
            )
    }
}
