use coffee::*;

struct Hello {
    clicks: u32,
}

impl View for Hello {
    fn render(&mut self, _cx: &mut Cx) -> Node {
        col()
            .size_full()
            .items_center()
            .justify_center()
            .gap(12)
            .bg(rgb(0x161618))
            .child(text("Hello from Coffee").size(28).bold())
            .child(
                button(text(format!("Clicked {} times", self.clicks)))
                    .on_click(|this: &mut Hello, _, _| this.clicks += 1),
            )
    }
}

coffee::app!(|cx: &mut Cx| {
    let hello = cx.new(Hello { clicks: 0 });
    cx.window(Window::new("Hello").size(900, 600).transparent_titlebar(), hello);
});
