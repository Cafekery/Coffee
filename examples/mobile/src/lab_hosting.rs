//! Lab page 2: views of the app's own, hosted where Coffee's layout puts them.
//!
//! A `UIPageControl` and a `UITextView` built by hand, and a thousand-row list whose rows each mount a
//! `native::button`, a `native::switch` and a small `BaristaBadgeView` of the app's own.

use crate::Barista;
use crate::theme::{Palette, paint_stripes, section, small_button};
use coffee::*;
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

/// How many rows the hosted list holds.
const HOST_ROWS: usize = 1_000;
/// Height of one row of the hosted list.
const HOST_ROW_H: f32 = 40.0;
/// How many pages the page control shows.
const PAGES: usize = 5;

static MADE: AtomicUsize = AtomicUsize::new(0);
static FREED: AtomicUsize = AtomicUsize::new(0);
static PLACED: AtomicUsize = AtomicUsize::new(0);
static REMOVED: AtomicUsize = AtomicUsize::new(0);

/// Badges made so far: one per row the list has built.
pub fn made() -> usize {
    MADE.load(Ordering::Relaxed)
}

/// Badges whose `dealloc` has run.
pub fn freed() -> usize {
    FREED.load(Ordering::Relaxed)
}

/// Badges alive right now: the ones in the rows the list holds.
pub fn alive() -> usize {
    made().saturating_sub(freed())
}

/// How many times Coffee placed a hosted view of ours (`native::on_placed`).
pub fn placed() -> usize {
    PLACED.load(Ordering::Relaxed)
}

/// How many badges Coffee has stopped hosting (`native::on_removed`).
pub fn removed() -> usize {
    REMOVED.load(Ordering::Relaxed)
}

/// Counts the list's own badges as Coffee stops hosting them, and lets go of the page control and the
/// text view when they leave the screen.
pub fn install_hooks() {
    native::on_removed(removed_hook);
}

fn removed_hook(view: *mut c_void) {
    if is_badge(view) {
        REMOVED.fetch_add(1, Ordering::Relaxed);
    }
    let gone = view as usize;
    if PAGE.with_borrow(|held| *held) == gone {
        PAGE.with_borrow_mut(|held| *held = 0);
    }
    if TEXT_VIEW.with_borrow(|held| *held) == gone {
        TEXT_VIEW.with_borrow_mut(|held| *held = 0);
    }
}

/// Keeps the page control's pointer while it is on screen: a keyed view is made once, so this is how
/// the buttons find it again after the page comes back.
fn page_placed(view: *mut c_void, _cx: &Cx) {
    PAGE.with_borrow_mut(|held| *held = view as usize);
}

/// Keeps the text view's pointer while it is on screen, as [`page_placed`] does for the page control.
fn text_view_placed(view: *mut c_void, _cx: &Cx) {
    TEXT_VIEW.with_borrow_mut(|held| *held = view as usize);
}

fn placed_hook(_view: *mut c_void, _cx: &Cx) {
    PLACED.fetch_add(1, Ordering::Relaxed);
}

impl Barista {
    pub fn hosting_page(&self, p: &Palette) -> Node {
        col()
            .gap(10)
            .child(section(
                p,
                "RAW UIPAGE CONTROL",
                col()
                    .gap(8)
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(
                                unsafe {
                                    let page = native::keyed("uikit-page-raw", || {
                                        make_page_control(PAGES, self.uikit_page)
                                    });
                                    native::on_placed(page, page_placed);
                                    native::view(page)
                                }
                                .key("uikit-page")
                                .ax_id("uikit-page")
                                .label("A page control of the app's own")
                                .w(150)
                                .h(30)
                                .on_change(
                                    |this: &mut Barista, e, cx| {
                                        this.uikit_page =
                                            (e.value.max(0.0) as usize).min(PAGES - 1);
                                        cx.haptic(Haptic::Selection);
                                    },
                                ),
                            )
                            .child(
                                small_button(p, "‹", "uikit-page-prev")
                                    .on_click(|this: &mut Barista, _, cx| this.step_page(cx, -1)),
                            )
                            .child(
                                small_button(p, "›", "uikit-page-next")
                                    .on_click(|this: &mut Barista, _, cx| this.step_page(cx, 1)),
                            )
                            .child(spacer())
                            .child(
                                text(format!("page {}/{}", self.uikit_page, PAGES - 1))
                                    .size(10)
                                    .mono()
                                    .color(p.dim),
                            ),
                    )
                    .child(
                        text("UIKit changes the page; its valueChanged: target tells the app")
                            .size(10)
                            .color(p.dim),
                    ),
            ))
            .child(section(
                p,
                "RAW UITEXTVIEW",
                col()
                    .gap(8)
                    .child(
                        unsafe {
                            let text_view = native::keyed("uikit-text-view-raw", || {
                                make_text_view("A text view of the app's own.")
                            });
                            native::on_placed(text_view, text_view_placed);
                            native::view(text_view)
                        }
                        .key("uikit-text-view")
                        .ax_id("uikit-text-view")
                        .label("A text view of the app's own")
                        .w_full()
                        .h(64)
                        .on_change(|this: &mut Barista, e, _| {
                            this.uikit_tv_len = e.value.max(0.0) as usize;
                        }),
                    )
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(
                                small_button(p, "Type a word", "uikit-tv-append").on_click(
                                    |this: &mut Barista, _, cx| this.append_text_view(cx),
                                ),
                            )
                            .child(spacer())
                            .child(
                                text(format!("{} characters", self.uikit_tv_len))
                                    .size(10)
                                    .mono()
                                    .color(p.dim),
                            ),
                    ),
            ))
            .child(section(p, "OVERLAY HIT ROUTING", self.overlay_pad(p)))
            .child(section(
                p,
                "LIQUID GLASS REFRACTION",
                stack()
                    .key("refract-card")
                    .w_full()
                    .h(84)
                    .rounded(14)
                    .clip()
                    .child(canvas(paint_stripes).size_full())
                    .child(native::glass(24).key("refract-glass").absolute().inset(12))
                    .child(
                        text("Glass over stripes")
                            .size(10)
                            .mono()
                            .color(rgba(0xffffffdd))
                            .absolute()
                            .left(16)
                            .bottom(14),
                    ),
            ))
            .child(self.host_list(p))
    }

    /// A `.below()` view under semi-transparent Metal, a hosted switch with a Coffee badge over its
    /// right half: touching the badge is Coffee's, touching the half it doesn't cover is UIKit's.
    fn overlay_pad(&self, p: &Palette) -> Node {
        let below = native::keyed("below-backdrop", make_backdrop);
        stack()
            .key("overlay-demo")
            .w_full()
            .h(150)
            .rounded(14)
            .clip()
            .bg(p.fill)
            .child(unsafe { native::view(below) }.absolute().inset(0).below())
            .child(col().absolute().inset(0).bg(rgba(0x00000044)))
            .child(
                text("above_native · below")
                    .size(10)
                    .mono()
                    .color(p.text)
                    .absolute()
                    .left(12)
                    .top(10),
            )
            .child(
                unsafe { native::view(native::keyed("under-switch-raw", || make_switch(false))) }
                    .key("under-switch")
                    .ax_id("under-switch")
                    .label("A hosted switch with a badge over half of it")
                    .absolute()
                    .left(20)
                    .top(56)
                    .w(52)
                    .h(32)
                    .on_change(|this: &mut Barista, e, cx| {
                        this.under_switch = e.value > 0.5;
                        cx.haptic(Haptic::Selection);
                    }),
            )
            .child(
                col()
                    .key("over-badge")
                    .ax_id("over-badge")
                    .label("A Coffee badge over the switch's right half")
                    .absolute()
                    .left(46)
                    .top(56)
                    .w(26)
                    .h(32)
                    .rounded(6)
                    .bg(rgba(0xff9f0acc))
                    .above_native()
                    .on_click(|this: &mut Barista, _, cx| {
                        this.over_hits += 1;
                        cx.haptic(Haptic::Rigid);
                    }),
            )
            .child(
                text(format!(
                    "over {} · under {} · rows {} / {}",
                    self.over_hits, self.under_switch, self.row_clicks, self.row_btn_hits
                ))
                .size(10)
                .mono()
                .color(p.text)
                .absolute()
                .left(12)
                .top(104),
            )
    }

    /// A thousand rows, each with a hosted button, a hosted switch and a badge of the app's own.
    fn host_list(&self, p: &Palette) -> Node {
        let pal = *p;
        section(
            p,
            "HOSTED LIST · 1,000 RECYCLING ROWS",
            col()
                .gap(8)
                .child(
                    text(format!(
                        "made {} · freed {} · alive {} · placed {} · removed {}",
                        made(),
                        freed(),
                        alive(),
                        placed(),
                        removed()
                    ))
                    .size(10)
                    .mono()
                    .color(p.dim),
                )
                .child(
                    list(HOST_ROWS)
                        .key("host-list")
                        .ax_id("host-list")
                        .label("A thousand hosted rows")
                        .w_full()
                        .h(280)
                        .rounded(12)
                        .item_height(HOST_ROW_H)
                        .item(move |this: &Barista, i| this.host_row(&pal, i)),
                ),
        )
    }

    fn host_row(&self, p: &Palette, i: usize) -> Node {
        let badge = native::keyed(format!("host-badge-raw-{i}"), make_badge);
        native::on_placed(badge, placed_hook);
        row()
            .h(HOST_ROW_H)
            .px(8)
            .gap(8)
            .items_center()
            .key(format!("host-row-{i}"))
            .ax_id(format!("host-row-{i}"))
            .label(format!("Hosted row {i}"))
            .bg(if i.is_multiple_of(2) { p.card } else { p.fill })
            .on_click(move |this: &mut Barista, _, _| this.row_clicks += 1)
            .child(text(format!("{i:04}")).size(10).mono().color(p.dim).w(34))
            .child(
                native::button(&format!("Row {i}"))
                    .key(format!("host-btn-{i}"))
                    .ax_id(format!("host-btn-{i}"))
                    .label(format!("Row {i}'s button"))
                    .w(88)
                    .h(32)
                    .on_change(move |this: &mut Barista, _, cx| {
                        this.row_btn_hits += 1;
                        if i == 0 {
                            cx.haptic(Haptic::Light);
                        }
                    }),
            )
            .child(
                native::switch(self.row_switch)
                    .key(format!("host-switch-{i}"))
                    .ax_id(format!("host-switch-{i}"))
                    .label(format!("Row {i}'s switch"))
                    .w(40)
                    .h(24)
                    .on_change(move |this: &mut Barista, e, _| this.row_switch = e.value > 0.5),
            )
            .child(
                unsafe { native::view(badge) }
                    .key(format!("host-badge-{i}"))
                    .ax_id(format!("host-badge-{i}"))
                    .label(format!("Row {i}'s badge"))
                    .w(18)
                    .h(18),
            )
    }

    /// Asks the hosted page control to take a step, then fires the control's own action, so the app
    /// learns the page the way it does from a finger: from the view.
    fn step_page(&mut self, _cx: &mut Cx, delta: i32) {
        let next = (self.uikit_page as i32 + delta).clamp(0, PAGES as i32 - 1) as usize;
        page_step(next);
    }

    fn append_text_view(&mut self, _cx: &mut Cx) {
        append_to_text_view(" · more");
    }
}

/// One page control, made once and kept by `native::keyed`.
#[cfg(target_os = "ios")]
fn make_page_control(pages: usize, current: usize) -> *mut c_void {
    use coffee::sys::objc::{Id, send};
    // SAFETY: UIKit's own constructors and the documented property setters, on the main thread.
    unsafe {
        let control: Id = send(class!("UIPageControl").0, sel!("alloc"), ());
        let frame = coffee::sys::CGRect::new(0.0, 0.0, 150.0, 30.0);
        let control: Id = send(control, sel!("initWithFrame:"), (frame,));
        let _: () = send(control, sel!("setNumberOfPages:"), (pages as isize,));
        let _: () = send(control, sel!("setCurrentPage:"), (current as isize,));
        let _: () = send(
            control,
            sel!("setBackgroundColor:"),
            (coffee::sys::objc::NIL,),
        );
        let _: () = send(
            control,
            sel!("addTarget:action:forControlEvents:"),
            (page_target(), sel!("pageChanged:"), VALUE_CHANGED),
        );
        PAGE.with_borrow_mut(|p| *p = control as usize);
        control
    }
}

#[cfg(target_os = "macos")]
fn make_page_control(pages: usize, current: usize) -> *mut c_void {
    use coffee::sys::objc::{Id, send};
    // SAFETY: AppKit's own constructors and the documented property setters, on the main thread.
    unsafe {
        let control: Id = send(class!("NSSegmentedControl").0, sel!("alloc"), ());
        let frame = coffee::sys::CGRect::new(0.0, 0.0, 150.0, 30.0);
        let control: Id = send(control, sel!("initWithFrame:"), (frame,));
        let _: () = send(control, sel!("setSegmentCount:"), (pages as isize,));
        let _: () = send(control, sel!("setSegmentStyle:"), (2isize,));
        for i in 0..pages {
            let label = coffee::sys::nsstring(&format!("{}", i + 1));
            let _: () = send(control, sel!("setLabel:forSegment:"), (label, i as isize));
        }
        let _: () = send(control, sel!("setSelectedSegment:"), (current as isize,));
        let _: () = send(control, sel!("setTarget:"), (page_target(),));
        let _: () = send(control, sel!("setAction:"), (sel!("pageChanged:"),));
        PAGE.with_borrow_mut(|p| *p = control as usize);
        control
    }
}

/// One multi-line text view, made once and kept by `native::keyed`.
#[cfg(target_os = "ios")]
fn make_text_view(text: &str) -> *mut c_void {
    use coffee::sys::objc::{Id, send};
    // SAFETY: UIKit's own constructors, the documented setters and a delegate of ours, on the main thread.
    unsafe {
        let view: Id = send(class!("UITextView").0, sel!("alloc"), ());
        let frame = coffee::sys::CGRect::new(0.0, 0.0, 320.0, 64.0);
        let view: Id = send(view, sel!("initWithFrame:"), (frame,));
        let _: () = send(view, sel!("setText:"), (coffee::sys::nsstring(text),));
        let font: Id = send(class!("UIFont").0, sel!("systemFontOfSize:"), (13.0f64,));
        let _: () = send(view, sel!("setFont:"), (font,));
        let _: () = send(view, sel!("setDelegate:"), (text_delegate(),));
        TEXT_VIEW.with_borrow_mut(|p| *p = view as usize);
        view
    }
}

#[cfg(target_os = "macos")]
fn make_text_view(text: &str) -> *mut c_void {
    use coffee::sys::objc::{Id, send};
    // SAFETY: AppKit's own constructors, the documented setters and a delegate of ours, on the main thread.
    unsafe {
        let view: Id = send(class!("NSTextView").0, sel!("alloc"), ());
        let frame = coffee::sys::CGRect::new(0.0, 0.0, 320.0, 64.0);
        let view: Id = send(view, sel!("initWithFrame:"), (frame,));
        let _: () = send(view, sel!("setString:"), (coffee::sys::nsstring(text),));
        let _: () = send(view, sel!("setDelegate:"), (text_delegate(),));
        TEXT_VIEW.with_borrow_mut(|p| *p = view as usize);
        view
    }
}

/// One row's badge: a small teal view of the app's own.
#[cfg(target_os = "ios")]
fn make_badge() -> *mut c_void {
    use coffee::sys::objc::{Id, send};
    // SAFETY: alloc, init and the documented property setters of a UIView subclass of ours, on the main thread.
    unsafe {
        let view: Id = send(badge_class(), sel!("alloc"), ());
        let frame = coffee::sys::CGRect::new(0.0, 0.0, 18.0, 18.0);
        let view: Id = send(view, sel!("initWithFrame:"), (frame,));
        let tint: Id = send(class!("UIColor").0, sel!("systemTealColor"), ());
        let _: () = send(view, sel!("setBackgroundColor:"), (tint,));
        let _: () = send(
            view,
            sel!("setAccessibilityIdentifier:"),
            (coffee::sys::nsstring("host-badge"),),
        );
        MADE.fetch_add(1, Ordering::Relaxed);
        view
    }
}

#[cfg(target_os = "macos")]
fn make_badge() -> *mut c_void {
    use coffee::sys::objc::{Id, send};
    // SAFETY: alloc, init and the documented property setters of an NSView subclass of ours, on the main thread.
    unsafe {
        let view: Id = send(badge_class(), sel!("alloc"), ());
        let frame = coffee::sys::CGRect::new(0.0, 0.0, 18.0, 18.0);
        let view: Id = send(view, sel!("initWithFrame:"), (frame,));
        let tint: Id = send(class!("NSColor").0, sel!("systemTealColor"), ());
        let _: () = send(view, sel!("setWantsLayer:"), (true,));
        let layer: Id = send(view, sel!("layer"), ());
        let cg: Id = send(tint, sel!("CGColor"), ());
        let _: () = send(layer, sel!("setBackgroundColor:"), (cg,));
        MADE.fetch_add(1, Ordering::Relaxed);
        view
    }
}

/// The pink view under the Metal view, behind the overlay pad.
#[cfg(target_os = "ios")]
fn make_backdrop() -> *mut c_void {
    use coffee::sys::objc::{Id, send};
    // SAFETY: alloc, init and a documented property setter of a plain UIView, on the main thread.
    unsafe {
        let view: Id = send(class!("UIView").0, sel!("alloc"), ());
        let frame = coffee::sys::CGRect::new(0.0, 0.0, 100.0, 100.0);
        let view: Id = send(view, sel!("initWithFrame:"), (frame,));
        let tint: Id = send(class!("UIColor").0, sel!("systemPinkColor"), ());
        let _: () = send(view, sel!("setBackgroundColor:"), (tint,));
        view
    }
}

#[cfg(target_os = "macos")]
fn make_backdrop() -> *mut c_void {
    use coffee::sys::objc::{Id, send};
    // SAFETY: alloc, init and documented property setters of a plain NSView, on the main thread.
    unsafe {
        let view: Id = send(class!("NSView").0, sel!("alloc"), ());
        let frame = coffee::sys::CGRect::new(0.0, 0.0, 100.0, 100.0);
        let view: Id = send(view, sel!("initWithFrame:"), (frame,));
        let tint: Id = send(class!("NSColor").0, sel!("systemPinkColor"), ());
        let _: () = send(view, sel!("setWantsLayer:"), (true,));
        let layer: Id = send(view, sel!("layer"), ());
        let cg: Id = send(tint, sel!("CGColor"), ());
        let _: () = send(layer, sel!("setBackgroundColor:"), (cg,));
        view
    }
}

/// A hosted switch of the app's own, which the overlay pad's badge covers half of.
#[cfg(target_os = "ios")]
fn make_switch(on: bool) -> *mut c_void {
    use coffee::sys::objc::{Id, send};
    // SAFETY: alloc, init and documented setters of a UISwitch, on the main thread.
    unsafe {
        let view: Id = send(class!("UISwitch").0, sel!("alloc"), ());
        let frame = coffee::sys::CGRect::new(0.0, 0.0, 52.0, 32.0);
        let view: Id = send(view, sel!("initWithFrame:"), (frame,));
        let _: () = send(view, sel!("setOn:animated:"), (on, false));
        let _: () = send(
            view,
            sel!("addTarget:action:forControlEvents:"),
            (switch_target(), sel!("flipped:"), VALUE_CHANGED),
        );
        view
    }
}

#[cfg(target_os = "macos")]
fn make_switch(on: bool) -> *mut c_void {
    use coffee::sys::objc::{Id, send};
    // SAFETY: alloc, init and documented setters of an NSButton switch, on the main thread.
    unsafe {
        let view: Id = send(class!("NSButton").0, sel!("alloc"), ());
        let frame = coffee::sys::CGRect::new(0.0, 0.0, 46.0, 28.0);
        let view: Id = send(view, sel!("initWithFrame:"), (frame,));
        let _: () = send(view, sel!("setButtonType:"), (6isize,));
        let _: () = send(view, sel!("setState:"), (on as isize,));
        let _: () = send(view, sel!("setTarget:"), (switch_target(),));
        let _: () = send(view, sel!("setAction:"), (sel!("flipped:"),));
        view
    }
}

thread_local! {
    /// The live page control, so a Coffee button can ask UIKit to move it.
    static PAGE: std::cell::RefCell<usize> = const { std::cell::RefCell::new(0) };
    /// The live text view, so a Coffee button can type into it.
    static TEXT_VIEW: std::cell::RefCell<usize> = const { std::cell::RefCell::new(0) };
}

/// `UIControlEventValueChanged`.
#[cfg(target_os = "ios")]
const VALUE_CHANGED: usize = 1 << 12;

/// Moves the hosted page control to `page` and fires its own action, as a finger tapping it does.
fn page_step(page: usize) {
    use coffee::sys::objc::{Id, NIL, send};
    let control = PAGE.with_borrow(|p| *p) as Id;
    if control == NIL {
        return;
    }
    // SAFETY: the page control this page made, on the main thread. One with no superview is off
    // screen, and a step there would land on a view the page isn't showing.
    if unsafe { send::<_, Id>(control, sel!("superview"), ()) } == NIL {
        return;
    }
    #[cfg(target_os = "ios")]
    // SAFETY: two documented messages to the live page control, on the main thread.
    unsafe {
        let _: () = send(control, sel!("setCurrentPage:"), (page as isize,));
        let _: () = send(
            control,
            sel!("sendActionsForControlEvents:"),
            (VALUE_CHANGED,),
        );
    }
    #[cfg(target_os = "macos")]
    // SAFETY: three documented messages to the live segmented control, on the main thread.
    unsafe {
        let _: () = send(control, sel!("setSelectedSegment:"), (page as isize,));
        let action: coffee::sys::objc::Sel = send(control, sel!("action"), ());
        let target: Id = send(control, sel!("target"), ());
        let _: () = send(control, sel!("sendAction:to:"), (action, target));
    }
}

/// Adds `text` to the hosted text view and tells its delegate, as UIKit does on every keystroke.
fn append_to_text_view(text: &str) {
    use coffee::sys::objc::{Id, NIL, send};
    let view = TEXT_VIEW.with_borrow(|p| *p) as Id;
    if view == NIL {
        return;
    }
    // SAFETY: the text view this page made, on the main thread. One with no superview is off screen,
    // and typing into it would change a view the page isn't showing.
    if unsafe { send::<_, Id>(view, sel!("superview"), ()) } == NIL {
        return;
    }
    #[cfg(target_os = "ios")]
    // SAFETY: documented messages to the live text view and its delegate, on the main thread.
    unsafe {
        let current = coffee::sys::string_from(send(view, sel!("text"), ()));
        let _: () = send(
            view,
            sel!("setText:"),
            (coffee::sys::nsstring(&format!("{current}{text}")),),
        );
        let delegate: Id = send(view, sel!("delegate"), ());
        if delegate != NIL {
            let _: () = send(delegate, sel!("textViewDidChange:"), (view,));
        }
    }
    #[cfg(target_os = "macos")]
    // SAFETY: documented messages to the live NSTextView, on the main thread.
    unsafe {
        let current = coffee::sys::string_from(send(view, sel!("string"), ()));
        let next = format!("{current}{text}");
        let _: () = send(view, sel!("setString:"), (coffee::sys::nsstring(&next),));
        native::send(view, next.chars().count() as f32, &next);
    }
}

/// The page control's target: what UIKit calls when its value changes.
fn page_target() -> coffee::sys::objc::Id {
    use coffee::sys::objc::{Class, ClassBuilder, Id, Sel, send};
    use std::sync::OnceLock;
    static TARGET: OnceLock<usize> = OnceLock::new();
    *TARGET.get_or_init(|| {
        extern "C" fn changed(_: Id, _: Sel, sender: Id) {
            #[cfg(target_os = "ios")]
            // SAFETY: the live page control that fired, on the main thread.
            let page: isize = unsafe { send(sender, sel!("currentPage"), ()) };
            #[cfg(target_os = "macos")]
            // SAFETY: the live segmented control that fired, on the main thread.
            let page: isize = unsafe { send(sender, sel!("selectedSegment"), ()) };
            native::send(sender, page as f32, "");
        }
        let cls: Class = ClassBuilder::new(c"BaristaPageTarget", class!("NSObject"))
            .method(sel!("pageChanged:"), changed as *const c_void, c"v@:@")
            .register();
        cls.alloc_init() as usize
    }) as Id
}

/// The text view's delegate: an edit of the view reaches the app as its length.
fn text_delegate() -> coffee::sys::objc::Id {
    use coffee::sys::objc::{Class, ClassBuilder, Id, Sel, send};
    use std::sync::OnceLock;
    static DELEGATE: OnceLock<usize> = OnceLock::new();
    *DELEGATE.get_or_init(|| {
        #[cfg(target_os = "ios")]
        extern "C" fn changed(_: Id, _: Sel, view: Id) {
            // SAFETY: the live UITextView that edited, on the main thread.
            unsafe {
                let text = coffee::sys::string_from(send(view, sel!("text"), ()));
                native::send(view, text.chars().count() as f32, &text);
            }
        }
        #[cfg(target_os = "macos")]
        extern "C" fn changed(_: Id, _: Sel, note: Id) {
            // SAFETY: NSNotification whose object is the live NSTextView, on the main thread.
            unsafe {
                let view: Id = send(note, sel!("object"), ());
                let text = coffee::sys::string_from(send(view, sel!("string"), ()));
                native::send(view, text.chars().count() as f32, &text);
            }
        }
        #[cfg(target_os = "ios")]
        let sel = sel!("textViewDidChange:");
        #[cfg(target_os = "macos")]
        let sel = sel!("textDidChange:");
        let cls: Class = ClassBuilder::new(c"BaristaTextDelegate", class!("NSObject"))
            .method(sel, changed as *const c_void, c"v@:@")
            .register();
        cls.alloc_init() as usize
    }) as Id
}

/// The hosted switch's target: the overlay pad's switch is UIKit's, and tells the app when it flips.
fn switch_target() -> coffee::sys::objc::Id {
    use coffee::sys::objc::{Class, ClassBuilder, Id, Sel, send};
    use std::sync::OnceLock;
    static TARGET: OnceLock<usize> = OnceLock::new();
    *TARGET.get_or_init(|| {
        extern "C" fn flipped(_: Id, _: Sel, sender: Id) {
            // SAFETY: the live switch that fired, on the main thread.
            unsafe {
                #[cfg(target_os = "ios")]
                let on: bool = send(sender, sel!("isOn"), ());
                #[cfg(target_os = "macos")]
                let on: bool = send::<_, isize>(sender, sel!("state"), ()) != 0;
                native::send(sender, if on { 1.0 } else { 0.0 }, "");
            }
        }
        let cls: Class = ClassBuilder::new(c"BaristaSwitchTarget", class!("NSObject"))
            .method(sel!("flipped:"), flipped as *const c_void, c"v@:@")
            .register();
        cls.alloc_init() as usize
    }) as Id
}

/// The class `BaristaBadgeView` derives from: a `UIView` on a phone, an `NSView` on a Mac.
#[cfg(target_os = "ios")]
fn badge_base() -> coffee::sys::objc::Class {
    class!("UIView")
}

#[cfg(target_os = "macos")]
fn badge_base() -> coffee::sys::objc::Class {
    class!("NSView")
}

/// The badge's class: its `dealloc` counts the badges freed.
fn badge_class() -> *mut c_void {
    use coffee::sys::objc::{ClassBuilder, Id, Sel, send_super};
    use std::sync::OnceLock;
    static CLASS: OnceLock<usize> = OnceLock::new();
    *CLASS.get_or_init(|| {
        extern "C" fn dealloc(this: Id, _: Sel) {
            FREED.fetch_add(1, Ordering::Relaxed);
            // SAFETY: `[super dealloc]` on the object's own superclass, on the main thread.
            unsafe { send_super::<_, ()>(this, badge_base(), sel!("dealloc"), ()) };
        }
        let cls = ClassBuilder::new(c"BaristaBadgeView", badge_base())
            .method(sel!("dealloc"), dealloc as *const c_void, c"v@:")
            .register();
        cls.0 as usize
    }) as *mut c_void
}

/// Whether `view` is one of the list's badges.
fn is_badge(view: *mut c_void) -> bool {
    use coffee::sys::objc::{Id, NIL, send};
    if view.is_null() || std::ptr::eq(view, NIL) {
        return false;
    }
    // SAFETY: the view is still alive while Coffee hands it back, on the main thread.
    unsafe { send::<_, bool>(view as Id, sel!("isKindOfClass:"), (badge_class(),)) }
}
