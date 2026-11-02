//! Two menu bar items and no window: one with a native menu, and one with a panel of rows that a button
//! makes taller and shorter. `coffee status-items` says where they are.

use coffee::*;

struct Rows {
    more: bool,
}

impl View for Rows {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let ink = if cx.is_dark() { rgb(0xffffff) } else { rgb(0x000000) };
        col()
            .self_start()
            .w(308)
            .p(8)
            .children((1..=if self.more { 15 } else { 10 }).map(|i| row().h(24).px(8).items_center().child(text(format!("Row {i}")).color(ink))))
            .child(button(text(if self.more { "Fewer rows" } else { "More rows" }).color(ink)).key("more").on_click(|this: &mut Rows, _, _| this.more ^= true))
    }
}

/// What the menu's row counts.
struct Clicks(u32);

coffee::app!(before: || coffee::accessory(), |cx| {
    let clicks = cx.new(Clicks(0));
    let menu = Menu::new("")
        .item("Count", "", &clicks, |this: &mut Clicks, _, _| this.0 += 1)
        .title(&clicks, |this: &Clicks| format!("Count ({})", this.0))
        .separator()
        .item("Quit", "cmd-q", &clicks, |_: &mut Clicks, _, cx| cx.quit());
    cx.status_menu(StatusItem::new().square().symbol("list.bullet", "Menu example"), menu);
    let panel = StatusItem::new().system_menu().width(24).symbol("speaker.wave.3.fill", "Panel example").symbol_value(0.5).symbol_size(14, 500);
    cx.status_item(panel, |cx, _| cx.new(Rows { more: false }));
});
