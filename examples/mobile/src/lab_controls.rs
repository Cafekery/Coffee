//! Lab page 0: every built-in `native::*` control.
//!
//! `.enabled(false)` greys out a native control and stops it taking input: see `#ctl-btn-disabled` and `#ctl-switch-disabled`.

use crate::theme::{Palette, art, control_row, fixed, hsv, section, small_button};
use crate::{Barista, next_progress, stepped};
use coffee::*;

impl Barista {
    pub fn controls_page(&self, p: &Palette, dark: bool, scale: f32) -> Node {
        col()
            .gap(12)
            .child(section(
                p,
                "NATIVE · BUTTONS",
                col()
                    .gap(10)
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(
                                native::button("Push")
                                    .key("ctl-btn")
                                    .ax_id("ctl-btn")
                                    .label("Push the button")
                                    .h(32)
                                    .grow()
                                    .on_change(|this: &mut Barista, _, cx| {
                                        this.btn_hits += 1;
                                        cx.haptic(Haptic::Light);
                                    }),
                            )
                            .child(
                                native::button("Disabled")
                                    .key("ctl-btn-disabled")
                                    .ax_id("ctl-btn-disabled")
                                    .label("A disabled button")
                                    .enabled(false)
                                    .h(32)
                                    .grow(),
                            ),
                    )
                    .child(
                        native::default_button("Continue")
                            .key("controls-continue")
                            .ax_id("controls-continue")
                            .label("Continue, the default button")
                            .w_full()
                            .h(34)
                            .on_change(|this: &mut Barista, _, cx| {
                                this.def_hits += 1;
                                cx.haptic(Haptic::Selection);
                            }),
                    )
                    .child(
                        text(format!(
                            "{} pushes · {} continues · {} disabled",
                            self.btn_hits, self.def_hits, self.disabled_hits
                        ))
                        .size(10)
                        .color(p.dim),
                    ),
            ))
            .child(section(
                p,
                "NATIVE · CHECKBOX & RADIO",
                col()
                    .gap(8)
                    .child(
                        native::checkbox("Remember this brew", self.checked)
                            .key("ctl-check")
                            .ax_id("ctl-check")
                            .label("Remember this brew")
                            .h(28)
                            .on_change(|this: &mut Barista, e, cx| {
                                this.checked = e.value > 0.5;
                                cx.haptic(Haptic::Selection);
                            }),
                    )
                    .children((0..3).map(|i| {
                        let names = ["Pour over", "AeroPress", "Cold brew"];
                        native::radio(names[i], self.radio == i)
                            .key(format!("ctl-radio-{i}"))
                            .ax_id(format!("ctl-radio-{i}"))
                            .label(names[i])
                            .h(28)
                            .on_change(move |this: &mut Barista, e, cx| {
                                if e.value > 0.5 {
                                    this.radio = i;
                                    cx.haptic(Haptic::Selection);
                                }
                            })
                    })),
            ))
            .child(section(
                p,
                "NATIVE · SWITCHES",
                col()
                    .gap(12)
                    .child(control_row(
                        p,
                        "ProMotion 120 Hz",
                        native::switch(self.promotion)
                            .key("controls-promotion")
                            .ax_id("controls-promotion")
                            .label("ProMotion")
                            .w(46)
                            .h(28)
                            .on_change(|this: &mut Barista, e, cx| {
                                this.promotion = e.value > 0.5;
                                cx.haptic(Haptic::Selection);
                            }),
                    ))
                    .child(control_row(
                        p,
                        "Haptics",
                        native::switch(self.haptics_on)
                            .key("controls-haptics")
                            .ax_id("controls-haptics")
                            .label("Haptics")
                            .w(46)
                            .h(28)
                            .on_change(|this: &mut Barista, e, _| this.haptics_on = e.value > 0.5),
                    ))
                    .child(control_row(
                        p,
                        "Soft UI",
                        native::switch(self.soft_ui)
                            .key("controls-soft")
                            .ax_id("controls-soft")
                            .label("Soft UI")
                            .w(46)
                            .h(28)
                            .on_change(|this: &mut Barista, e, _| this.soft_ui = e.value > 0.5),
                    ))
                    .child(control_row(
                        p,
                        "Disabled switch",
                        native::switch(self.switch_disabled_on)
                            .key("ctl-switch-disabled")
                            .ax_id("ctl-switch-disabled")
                            .label("A disabled switch")
                            .enabled(false)
                            .w(46)
                            .h(28),
                    )),
            ))
            .child(section(
                p,
                "NATIVE · SLIDER & STEPPER",
                col()
                    .gap(10)
                    .child(
                        row()
                            .gap(12)
                            .items_center()
                            .child(
                                native::slider(self.level, 0.0..=1.0)
                                    .key("controls-slider")
                                    .ax_id("controls-slider")
                                    .label("Brew strength")
                                    .grow()
                                    .h(28)
                                    .on_change(|this: &mut Barista, e, cx| {
                                        this.level = e.value;
                                        this.slider_changes += 1;
                                        this.slider_phase = e.phase;
                                        if e.phase == Phase::Changed {
                                            this.slider_changed += 1;
                                        } else if e.phase == Phase::Ended {
                                            this.slider_ended += 1;
                                        }
                                        let step = (e.value * 10.0).round() as i32;
                                        if step != this.detent {
                                            this.detent = step;
                                            cx.haptic(Haptic::Selection);
                                        }
                                    }),
                            )
                            .child(
                                text(format!("{:>3.0}%", self.level * 100.0))
                                    .size(12)
                                    .mono()
                                    .color(p.text)
                                    .w(44),
                            ),
                    )
                    .child(
                        row()
                            .gap(12)
                            .items_center()
                            .child(
                                text(format!(
                                    "strength {} · {} changes · {:?}",
                                    fixed(self.level, 2),
                                    self.slider_changes,
                                    self.slider_phase
                                ))
                                .size(10)
                                .color(p.dim)
                                .grow(),
                            )
                            .child(
                                native::stepper(self.stepper, 0.0..=20.0, 2.0)
                                    .key("ctl-stepper")
                                    .ax_id("ctl-stepper")
                                    .label("Brew steps")
                                    .w(94)
                                    .h(30)
                                    .on_change(|this: &mut Barista, e, cx| {
                                        this.stepper = stepped(e.value, 0.0, 0.0..=20.0, 2.0);
                                        cx.haptic(Haptic::Selection);
                                    }),
                            )
                            .child(
                                text(format!("{:.0}/20", self.stepper))
                                    .size(10)
                                    .mono()
                                    .color(p.dim)
                                    .w(44),
                            ),
                    ),
            ))
            .child(section(
                p,
                "NATIVE · SEGMENTED",
                col()
                    .gap(8)
                    .child(
                        native::segmented(&["Day", "Week", "Month", "Year"], self.period)
                            .key("controls-segmented")
                            .ax_id("controls-segmented")
                            .label("Time span")
                            .w_full()
                            .h(32)
                            .on_change(|this: &mut Barista, e, cx| {
                                this.period = (e.value as usize).min(3);
                                cx.haptic(Haptic::Selection);
                            }),
                    )
                    .child(
                        text(format!(
                            "{} brews across the {}",
                            12 * (self.period + 1),
                            ["day", "week", "month", "year"][self.period.min(3)]
                        ))
                        .size(10)
                        .color(p.dim),
                    ),
            ))
            .child(section(
                p,
                "NATIVE · PICKERS",
                col()
                    .gap(10)
                    .child(control_row(
                        p,
                        "Appearance",
                        native::popup(&["System", "Light", "Dark"], self.theme)
                            .key("controls-theme")
                            .ax_id("controls-theme")
                            .label("Appearance")
                            .w(148)
                            .h(30)
                            .on_change(|this: &mut Barista, e, _| {
                                this.theme = (e.value.max(0.0) as usize).min(2)
                            }),
                    ))
                    .child(control_row(
                        p,
                        "Grouped",
                        native::popup_items(
                            &[
                                native::PopupItem::Header("Brew"),
                                native::PopupItem::Row("Pour Over"),
                                native::PopupItem::Row("AeroPress"),
                                native::PopupItem::Separator,
                                native::PopupItem::Header("Cold"),
                                native::PopupItem::Row("Cold Brew"),
                            ],
                            self.brew,
                        )
                        .key("ctl-popup-grouped")
                        .ax_id("ctl-popup-grouped")
                        .label("Brew method")
                        .w(148)
                        .h(30)
                        .on_change(|this: &mut Barista, e, _| {
                            this.brew = (e.value.max(0.0) as usize).min(2)
                        }),
                    ))
                    .child(control_row(
                        p,
                        "Date",
                        native::date_picker(&self.date)
                            .key("ctl-date")
                            .ax_id("ctl-date")
                            .label("Brew date")
                            .w(150)
                            .h(34)
                            .on_change(|this: &mut Barista, e, cx| {
                                if crate::is_iso_date(e.text) {
                                    this.date = e.text.to_string();
                                    cx.haptic(Haptic::Selection);
                                }
                            }),
                    ))
                    .child(control_row(
                        p,
                        "Colour",
                        row()
                            .gap(8)
                            .items_center()
                            .child(
                                col()
                                    .w(26)
                                    .h(26)
                                    .rounded(8)
                                    .bg(self.color)
                                    .border(1, p.line)
                                    .key("ctl-color-swatch")
                                    .ax_id("ctl-color-swatch")
                                    .label(format!("The well's colour, {}", self.color.to_hex())),
                            )
                            .child(
                                native::color_well(self.color)
                                    .key("ctl-color")
                                    .ax_id("ctl-color")
                                    .label("Tint colour")
                                    .w(52)
                                    .h(30)
                                    .on_change(|this: &mut Barista, e, cx| {
                                        if let Some(c) = Color::parse_hex(e.text) {
                                            this.color = c;
                                            cx.haptic(Haptic::Selection);
                                        }
                                    }),
                            )
                            .child(text(self.color.to_hex()).size(10).mono().color(p.dim)),
                    )),
            ))
            .child(section(
                p,
                "NATIVE · TEXT FIELDS",
                col()
                    .gap(10)
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(
                                native::field(&self.name)
                                    .key("controls-field")
                                    .ax_id("controls-field")
                                    .label("Display name")
                                    .grow()
                                    .h(30)
                                    .on_change(|this: &mut Barista, e, cx| {
                                        this.name = e.text.trim().to_string();
                                        cx.haptic(Haptic::Success);
                                    }),
                            )
                            .child(small_button(p, "Rename", "ctl-rename-field").on_click(
                                |this: &mut Barista, _, _| {
                                    this.rename_draft.clear();
                                    this.dropped_text.clear();
                                    this.renaming = true;
                                },
                            ))
                            .child(
                                small_button(p, "Drop", "ctl-drop-field")
                                    .on_click(|this: &mut Barista, _, _| this.renaming = false),
                            ),
                    )
                    .child(self.renaming.then(|| {
                        native::field(&self.rename_draft)
                            .key("ctl-rename")
                            .ax_id("ctl-rename")
                            .label("A field about to be dropped")
                            .w_full()
                            .h(30)
                            .on_change(|this: &mut Barista, e, _| {
                                this.rename_draft = e.text.to_string();
                                this.dropped_text = e.text.to_string();
                            })
                    }))
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(
                                native::secure_field(&self.secret)
                                    .key("ctl-secure")
                                    .ax_id("ctl-secure")
                                    .label("Password")
                                    .grow()
                                    .h(30)
                                    .on_change(|this: &mut Barista, e, cx| {
                                        this.secret = e.text.to_string();
                                        this.secure_len = this.secret.chars().count();
                                        this.secure_ok = this.secret == "hunter2";
                                        cx.haptic(Haptic::Selection);
                                    }),
                            )
                            .child(
                                text(format!(
                                    "{} chars{}",
                                    self.secure_len,
                                    if self.secure_ok { " ✓" } else { "" }
                                ))
                                .size(10)
                                .mono()
                                .color(p.dim),
                            ),
                    )
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(
                                native::stepping_field(&self.step_field.to_string())
                                    .key("ctl-step-field")
                                    .ax_id("ctl-step-field")
                                    .label("A steppable number")
                                    .grow()
                                    .h(30)
                                    .on_change(|this: &mut Barista, e, cx| {
                                        if e.value != 0.0 {
                                            this.step_field =
                                                (this.step_field + e.value as i32).clamp(-99, 99);
                                        } else if let Ok(n) = e.text.trim().parse::<i32>() {
                                            this.step_field = n.clamp(-99, 99);
                                        }
                                        cx.haptic(Haptic::Selection);
                                    }),
                            )
                            .child(
                                text(format!("{:>3}", self.step_field))
                                    .size(10)
                                    .mono()
                                    .color(p.dim),
                            ),
                    )
                    .child(
                        native::search_field(&self.lab_query)
                            .key("ctl-search")
                            .ax_id("ctl-search")
                            .label("Search the lab")
                            .w_full()
                            .h(32)
                            .on_change(|this: &mut Barista, e, _| {
                                this.lab_query = e.text.to_string()
                            }),
                    )
                    .child(
                        text(format!(
                            "dropped [{}] · query [{}]",
                            self.dropped_text, self.lab_query
                        ))
                        .size(10)
                        .color(p.dim),
                    ),
            ))
            .child(section(
                p,
                "NATIVE · PROGRESS & SPINNER",
                col()
                    .gap(10)
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(
                                native::progress(self.progress)
                                    .key("ctl-progress")
                                    .ax_id("ctl-progress")
                                    .label("Fermenting")
                                    .ax_value(fixed(self.progress, 2))
                                    .grow()
                                    .h(8),
                            )
                            .child(
                                text(fixed(self.progress, 2))
                                    .size(10)
                                    .mono()
                                    .color(p.dim)
                                    .w(36),
                            ),
                    )
                    .child(
                        row()
                            .gap(10)
                            .items_center()
                            .child(
                                small_button(p, "Step progress", "ctl-progress-step").on_click(
                                    |this: &mut Barista, _, cx| {
                                        this.progress = next_progress(this.progress);
                                        cx.haptic(Haptic::Light);
                                    },
                                ),
                            )
                            .child(small_button(p, "Spinner", "ctl-spinner-toggle").on_click(
                                |this: &mut Barista, _, cx| {
                                    this.spinner_on = !this.spinner_on;
                                    cx.haptic(Haptic::Light);
                                },
                            ))
                            .child(spacer())
                            .child(if self.spinner_on {
                                native::spinner()
                                    .key("controls-spinner")
                                    .ax_id("controls-spinner")
                                    .label("Indexing the library")
                                    .w(20)
                                    .h(20)
                            } else {
                                text("idle")
                                    .size(11)
                                    .color(p.dim)
                                    .key("spinner-off")
                                    .ax_id("spinner-off")
                            }),
                    ),
            ))
            .child(section(p, "LIQUID GLASS", self.glass_card(p, dark, scale)))
    }

    /// Real Liquid Glass over vivid artwork that runs past its edges on every side, so the lens has
    /// something to bend: a glass over a flat card refracts nothing.
    fn glass_card(&self, p: &Palette, dark: bool, scale: f32) -> Node {
        stack()
            .key("glass-card")
            .w_full()
            .h(144)
            .rounded(24)
            .clip()
            .bg_gradient(art(0.58, dark))
            .child(col().absolute().left(-28).top(-18).w(150).h(150).rounded_full().bg(hsv(0.06, 0.85, 0.98)))
            .child(col().absolute().right(-30).bottom(-34).w(170).h(170).rounded_full().bg(hsv(0.82, 0.78, 0.96)))
            .child(
                stack()
                    .absolute()
                    .inset(12)
                    .child(native::glass(20).key("glass-view").size_full())
                    .child(
                        col()
                            .absolute()
                            .inset(0)
                            .above_native()
                            .p(14)
                            .gap(6)
                            .justify_center()
                            .child(
                                row()
                                    .gap(8)
                                    .items_center()
                                    .child(symbol("sparkles").size(13).color(p.accent))
                                    .child(text("Liquid Glass").size(12).weight(680).color(p.text))
                                    .child(spacer())
                                    .child(text(format!("scale {scale:.1}x")).size(10).mono().color(p.dim)),
                            )
                            .child(
                                text("A UIKit glass view with Coffee's own glyphs drawn over it, in the window's second Metal layer.")
                                    .size(11)
                                    .color(p.dim)
                                    .lines(2),
                            ),
                    ),
            )
    }
}
