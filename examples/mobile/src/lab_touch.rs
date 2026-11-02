//! Lab page 3: touch gestures, keyboard lifecycle, all nine haptics, pasteboard round-trip, a
//! `Spring::SNAPPY` transition that settles to zero idle frames, and explicit VoiceOver roles.

use crate::Barista;
use crate::theme::{Palette, fixed, section, small_button};
use coffee::pasteboard::{self, Item};
use coffee::*;

/// All nine system haptic kinds, in display order, with their keys and labels.
const HAPTICS: [(&str, &str, Haptic); 9] = [
    ("Light", "haptic-light", Haptic::Light),
    ("Medium", "haptic-medium", Haptic::Medium),
    ("Heavy", "haptic-heavy", Haptic::Heavy),
    ("Soft", "haptic-soft", Haptic::Soft),
    ("Rigid", "haptic-rigid", Haptic::Rigid),
    ("Selection", "haptic-selection", Haptic::Selection),
    ("Success", "haptic-success", Haptic::Success),
    ("Warning", "haptic-warning", Haptic::Warning),
    ("Error", "haptic-error", Haptic::Error),
];

/// Text written and read back through `pasteboard::general()` on Page 3.
pub const PB_SAMPLE: &str = "barista-pb-42";

impl Barista {
    pub fn touch_page(&self, p: &Palette, kb: f32) -> Node {
        col()
            .gap(12)
            .child(section(
                p,
                "KEYBOARD & TEXT INPUTS",
                col()
                    .gap(10)
                    .child(
                        input(&self.note)
                            .key("note-input")
                            .ax_id("note-input")
                            .label("Tasting note")
                            .placeholder("Tasting note…")
                            .w_full()
                            .h(36)
                            .px(10)
                            .rounded(10)
                            .bg(p.fill)
                            .color(p.text)
                            .size(13)
                            .on_change(|this: &mut Barista, e, _| this.note = e.text.to_string()),
                    )
                    .child(
                        editor(&self.memo)
                            .key("note-editor")
                            .ax_id("note-editor")
                            .label("Brew memo")
                            .w_full()
                            .h(84)
                            .p(10)
                            .rounded(10)
                            .bg(p.fill)
                            .color(p.text)
                            .size(13)
                            .on_change(|this: &mut Barista, e, _| this.memo = e.text.to_string()),
                    )
                    .child(
                        native::field(&self.kb_field)
                            .key("kb-native-field")
                            .ax_id("kb-native-field")
                            .label("Native keyboard field")
                            .w_full()
                            .h(34)
                            .on_change(|this: &mut Barista, e, _| {
                                this.kb_field = e.text.to_string()
                            }),
                    )
                    .child(
                        text(format!(
                            "kb={kb:.0}pt · note [{}] · memo {}L/{}c · native [{}]",
                            self.note,
                            self.memo.lines().count(),
                            self.memo.chars().count(),
                            self.kb_field,
                        ))
                        .size(10)
                        .mono()
                        .color(p.dim),
                    ),
            ))
            .child(section(
                p,
                "2D TOUCH PAD",
                col().gap(8).child(
                    col()
                        .w_full()
                        .h(130)
                        .rounded(14)
                        .bg(p.fill)
                        .border(1, p.line)
                        .items_center()
                        .justify_center()
                        .gap(4)
                        .key("touch-pad")
                        .ax_id("touch-pad")
                        .label("2D touch gesture pad")
                        .on_click(|this: &mut Barista, e, cx| {
                            this.tap_clicks = e.clicks;
                            cx.haptic(Haptic::Light);
                        })
                        .on_drag(|this: &mut Barista, e, _| match e.phase {
                            Phase::Began => {
                                this.drag_began += 1;
                                this.drag_origin = e.pos;
                                this.drag_dx = 0.0;
                                this.drag_dy = 0.0;
                            }
                            Phase::Changed => {
                                this.drag_moves += 1;
                                this.drag_dx = e.pos.x - this.drag_origin.x;
                                this.drag_dy = e.pos.y - this.drag_origin.y;
                            }
                            Phase::Ended | Phase::Cancelled => {
                                this.drag_ended += 1;
                                this.drag_dx = e.pos.x - this.drag_origin.x;
                                this.drag_dy = e.pos.y - this.drag_origin.y;
                            }
                            _ => {}
                        })
                        .on_pinch(|this: &mut Barista, e, cx| {
                            this.pad_zoom = (this.pad_zoom * (1.0 + e.value)).clamp(0.25, 4.0);
                            if e.phase == Phase::Ended {
                                cx.haptic(Haptic::Selection);
                            }
                        })
                        .on_right_click(|this: &mut Barista, _, cx| {
                            this.right_clicks += 1;
                            cx.haptic(Haptic::Medium);
                        })
                        .child(symbol("hand.draw").size(20).color(p.accent))
                        .child(
                            text("Tap, double-tap, drag, pinch, long press")
                                .size(12)
                                .weight(620)
                                .color(p.text),
                        )
                        .child(
                            text(format!(
                                "clicks={} · drag {}/{}/{} ({:.0},{:.0}) · zoom {}x · hold={}",
                                self.tap_clicks,
                                self.drag_began,
                                self.drag_moves,
                                self.drag_ended,
                                self.drag_dx,
                                self.drag_dy,
                                fixed(self.pad_zoom, 2),
                                self.right_clicks,
                            ))
                            .size(10)
                            .mono()
                            .color(p.dim),
                        ),
                ),
            ))
            .child(section(
                p,
                "HAPTICS · ALL 9 VARIANTS",
                col()
                    .gap(8)
                    .child(row().wrap().gap(8).children(HAPTICS.iter().map(
                        |&(label, key, kind)| {
                            small_button(p, label, key).on_click(
                                move |this: &mut Barista, _, cx| {
                                    this.haptics_fired += 1;
                                    cx.haptic(kind);
                                },
                            )
                        },
                    )))
                    .child(
                        text(format!("{} haptics fired", self.haptics_fired))
                            .size(10)
                            .mono()
                            .color(p.dim),
                    ),
            ))
            .child(section(
                p,
                "PASTEBOARD",
                col().gap(8).child(
                    row()
                        .gap(10)
                        .items_center()
                        .child(small_button(p, "Write sample", "pb-write").on_click(
                            |_: &mut Barista, _, cx| {
                                pasteboard::general().set(&[Item::Text(PB_SAMPLE)]);
                                cx.haptic(Haptic::Light);
                            },
                        ))
                        .child(small_button(p, "Read clipboard", "pb-read").on_click(
                            |this: &mut Barista, _, cx| {
                                this.pb_text = pasteboard::general().text().unwrap_or_default();
                                cx.haptic(Haptic::Selection);
                            },
                        ))
                        .child(spacer())
                        .child(
                            text(format!("[{}]", self.pb_text))
                                .size(10)
                                .mono()
                                .color(p.dim),
                        ),
                ),
            ))
            .child(section(
                p,
                "SPRING · SNAPPY",
                col()
                    .gap(10)
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(small_button(p, "Spring", "spring-toggle").on_click(
                                |this: &mut Barista, _, cx| {
                                    this.spring_on = !this.spring_on;
                                    this.spring_ticks = 18;
                                    cx.haptic(Haptic::Light);
                                },
                            ))
                            .child(spacer())
                            .child(
                                text(format!(
                                    "on={} · ticks={}",
                                    self.spring_on, self.spring_ticks
                                ))
                                .size(10)
                                .mono()
                                .color(p.dim),
                            ),
                    )
                    .child(
                        stack()
                            .w_full()
                            .h(38)
                            .rounded(12)
                            .bg(p.fill)
                            .border(1, p.line)
                            .child(
                                col()
                                    .key("spring-pill")
                                    .ax_id("spring-pill")
                                    .absolute()
                                    .top(5)
                                    .left(if self.spring_on { 170.0 } else { 6.0 })
                                    .w(if self.spring_on { 92.0 } else { 64.0 })
                                    .h(28)
                                    .rounded(9)
                                    .bg(if self.spring_on { p.good } else { p.accent })
                                    .transition(Spring::SNAPPY),
                            ),
                    ),
            ))
            .child(section(
                p,
                "VOICEOVER · EXPLICIT ROLES",
                col()
                    .gap(8)
                    .key("ax-group")
                    .ax(Role::Group)
                    .ax_id("ax-group")
                    .label("Brew accessibility group")
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .h(28)
                            .px(10)
                            .rounded(8)
                            .bg(p.fill)
                            .key("ax-checkbox")
                            .ax(Role::Checkbox)
                            .ax_id("ax-checkbox")
                            .label("Pre-infusion")
                            .ax_value(if self.checked { 1 } else { 0 })
                            .child(text("Role::Checkbox · Pre-infusion").size(12).color(p.text)),
                    )
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .h(28)
                            .px(10)
                            .rounded(8)
                            .bg(p.fill)
                            .key("ax-radio")
                            .ax(Role::Radio)
                            .ax_id("ax-radio")
                            .label("Fine grind")
                            .ax_value(1)
                            .child(text("Role::Radio · Fine grind").size(12).color(p.text)),
                    )
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .h(28)
                            .px(10)
                            .rounded(8)
                            .bg(p.fill)
                            .key("ax-slider")
                            .ax(Role::Slider)
                            .ax_id("ax-slider")
                            .label("Extraction")
                            .ax_value(50)
                            .child(text("Role::Slider · Extraction 50").size(12).color(p.text)),
                    )
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .h(28)
                            .px(10)
                            .rounded(8)
                            .bg(p.fill)
                            .key("ax-progress")
                            .ax(Role::ProgressIndicator)
                            .ax_id("ax-progress")
                            .label("Steeping")
                            .ax_value(0.75)
                            .child(
                                text("Role::ProgressIndicator · Steeping 0.75")
                                    .size(12)
                                    .color(p.text),
                            ),
                    )
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(
                                button(
                                    text("VoiceOver press")
                                        .size(12)
                                        .weight(680)
                                        .color(Color::WHITE),
                                )
                                .key("ax-action-btn")
                                .ax_id("ax-action-btn")
                                .label("Run VoiceOver action")
                                .px(14)
                                .h(34)
                                .rounded_full()
                                .bg(p.accent)
                                .on_click(
                                    |this: &mut Barista, _, cx| {
                                        this.ax_hits += 1;
                                        cx.haptic(Haptic::Success);
                                    },
                                ),
                            )
                            .child(spacer())
                            .child(
                                text(format!("ax_hits={}", self.ax_hits))
                                    .size(10)
                                    .mono()
                                    .color(p.dim),
                            ),
                    ),
            ))
    }
}
