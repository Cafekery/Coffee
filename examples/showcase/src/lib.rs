//! Spectrum — one Coffee view, including all the art and controls, on desktop and web.

mod art;
mod icons;

use coffee::*;

const INK: Color = rgb(0x17181c);
const BLUE: Color = rgb(0x2456ed);
const PAPER: Color = rgb(0xf4f4f6);
const HAIRLINE: Color = rgb(0xe2e3e8);
const CARD_SHADOW: Shadow = Shadow {
    x: 0.0,
    y: 2.0,
    blur: 6.0,
    spread: -1.0,
    color: rgba(0x17182b12),
};
const INITIAL: u8 = 56;
const COVER_WIDTH: u32 = 1440;
const ROW_GAP: f32 = 3.0;

struct Preset {
    id: usize,
    name: String,
    seed: usize,
    thumbnail: Pixels,
    intensity: u8,
    favorite: bool,
}

struct Studio {
    presets: Vec<Preset>,
    visible: Vec<usize>,
    selected: usize,
    query: String,
    draft: Option<String>,
    intensity: u8,
    cover: Pixels,
}

fn print(seed: usize, width: u32) -> Pixels {
    let height = width * 3 / 5;
    Pixels::new(width, height, 2.0, art::print(seed, width, height))
}

impl Studio {
    fn new() -> Self {
        let presets: Vec<_> = art::names()
            .enumerate()
            .map(|(id, name)| Preset {
                id,
                name: name.to_string(),
                seed: id,
                thumbnail: print(id, 120),
                intensity: INITIAL,
                favorite: false,
            })
            .collect();
        Self {
            visible: (0..presets.len()).collect(),
            presets,
            selected: 0,
            query: String::new(),
            draft: None,
            intensity: INITIAL,
            cover: print(0, COVER_WIDTH),
        }
    }

    fn filter(&mut self, query: &str, cx: &mut Cx) {
        self.query = query.to_owned();
        let q = query.trim().to_lowercase();
        self.visible = (0..self.presets.len())
            .filter(|&i| q.is_empty() || self.presets[i].name.to_lowercase().contains(&q))
            .collect();
        cx.scroll_to("presets", pt(0.0, 0.0), false);
    }

    fn select(&mut self, index: usize) {
        if index != self.selected {
            let preset = &self.presets[index];
            if preset.seed != self.presets[self.selected].seed {
                self.cover = print(preset.seed, COVER_WIDTH);
            }
            self.intensity = preset.intensity;
            self.selected = index;
        }
    }

    fn shuffle(&mut self, row_height: f32, cx: &mut Cx) {
        let next = (self.selected + 1) % self.presets.len();
        self.select(next);
        let pos = self
            .visible
            .iter()
            .position(|&i| i == next)
            .unwrap_or_else(|| {
                self.filter("", cx);
                next
            });
        let scroll = cx.scroll("presets");
        let top = pos as f32 * (row_height + ROW_GAP);
        let bottom = top + row_height;
        if top < scroll.offset.y || bottom > scroll.offset.y + scroll.viewport.h {
            cx.scroll_to("presets", pt(0.0, top), true);
        }
    }

    fn cancel(&mut self, cx: &mut Cx) {
        self.draft = None;
        cx.blur();
    }

    fn create(&mut self, cx: &mut Cx) {
        let Some(name) = self
            .draft
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            cx.focus("name");
            return;
        };
        let source = &self.presets[self.selected];
        let copy = Preset {
            id: self.presets.len(),
            name: name.to_owned(),
            seed: source.seed,
            thumbnail: source.thumbnail.clone(),
            intensity: self.intensity,
            favorite: false,
        };
        self.presets.insert(0, copy);
        self.selected = 0;
        self.filter("", cx);
        self.cancel(cx);
    }

    fn preset_row(&self, pos: usize, compact: bool) -> Node {
        let index = self.visible[pos];
        let preset = &self.presets[index];
        let selected = index == self.selected;
        let key = format!("preset-{}", preset.id);
        let size = if compact { 34 } else { 40 };
        row()
            .key(&key)
            .ax_id(&key)
            .label(&preset.name)
            .ax_selected(selected)
            .items_center()
            .px(10)
            .gap(13)
            .rounded(12)
            .cursor(Cursor::Pointer)
            .when(selected, |n| n.bg(BLUE))
            .when(!selected, |n| {
                n.hover(|n| n.bg(PAPER)).active(|n| n.bg(rgb(0xe6ebfc)))
            })
            .child(image(&preset.thumbnail).w(size).h(size).rounded(8))
            .child(
                text(&preset.name)
                    .grow()
                    .truncate()
                    .size(15)
                    .weight(if selected { 600 } else { 500 })
                    .color(if selected { Color::WHITE } else { INK }),
            )
            .on_click(move |this: &mut Studio, _, _| this.select(index))
    }

    fn library(&self, compact: bool, row_height: f32, focused: bool) -> Node {
        let search = stack()
            .h(42)
            .mx(if compact { 16 } else { 20 })
            .mt(if compact { 12 } else { 22 })
            .child(
                input(&self.query)
                    .key("search")
                    .ax_id("search")
                    .label("Search presets")
                    .placeholder("Search presets")
                    .size_full()
                    .pl(40)
                    .pr(12)
                    .py(10)
                    .size(15)
                    .color(INK)
                    .caret_color(BLUE)
                    .bg(if focused { Color::WHITE } else { PAPER })
                    .border(1, if focused { BLUE } else { HAIRLINE })
                    .rounded(11)
                    .transition(Spring::SNAPPY)
                    .when(self.draft.is_some(), Node::passthrough)
                    .on_change(|this: &mut Studio, e, cx| this.filter(e.text, cx)),
            )
            .child(icons::search().absolute().left(13).center_y().passthrough());
        let rows = list(self.visible.len())
            .key("presets")
            .ax_id("presets")
            .label("Preset library")
            .size_full()
            .px(12)
            .pb(12)
            .indicators()
            .item_height(row_height)
            .gap_y(ROW_GAP)
            .item(move |this: &Studio, pos| this.preset_row(pos, compact));
        col()
            .bg(Color::WHITE)
            .when(!compact, |n| n.w(284).pt(30).border_r(1, HAIRLINE))
            .when(compact, |n| n.h(252).pt(14).border_b(1, HAIRLINE))
            .child(
                row()
                    .px(if compact { 16 } else { 23 })
                    .h(if compact { 34 } else { 44 })
                    .items_center()
                    .gap(10)
                    .child(icons::mark())
                    .child(text("Spectrum").color(INK).size(24).bold().tracking(-0.85)),
            )
            .child(search)
            .child(
                text("PRESET LIBRARY")
                    .mx(if compact { 20 } else { 24 })
                    .mt(if compact { 14 } else { 28 })
                    .mb(if compact { 8 } else { 12 })
                    .color(rgb(0x686b75))
                    .size(11)
                    .weight(650)
                    .tracking(1.2),
            )
            .child(
                stack()
                    .grow()
                    .child(rows)
                    .child(self.visible.is_empty().then(|| {
                        text("No matching presets")
                            .absolute()
                            .top(16)
                            .center_x()
                            .size(14)
                            .color(rgb(0x696d76))
                    })),
            )
    }

    fn header(&self, compact: bool) -> Node {
        let preset = &self.presets[self.selected];
        let star = secondary(
            "favorite",
            if preset.favorite {
                "Remove from favorites"
            } else {
                "Add to favorites"
            },
        )
        .ax_selected(preset.favorite)
        .w(44)
        .when(preset.favorite, |n| {
            n.bg(rgb(0xe8eeff)).border(1, rgb(0xcad9ff))
        })
        .transition(Spring::SNAPPY)
        .child(icons::star(preset.favorite))
        .on_click(|this: &mut Studio, _, _| this.presets[this.selected].favorite ^= true);
        let save = primary("save", "Save")
            .px(if compact { 14 } else { 20 })
            .gap(8)
            .child(icons::bookmark())
            .child(button_label("Save", Color::WHITE))
            .on_click(|this: &mut Studio, _, cx| {
                this.draft = Some(String::new());
                cx.focus("name");
            });
        row()
            .items_center()
            .gap(if compact { 8 } else { 12 })
            .h(44)
            .child(
                text(&preset.name)
                    .key("title")
                    .ax_id("title")
                    .label(&preset.name)
                    .grow()
                    .size(if compact { 25 } else { 32 })
                    .weight(700)
                    .tracking(-0.9)
                    .color(INK)
                    .truncate(),
            )
            .child(star)
            .child(save)
    }

    fn preview(&self) -> Node {
        let level = self.intensity as f32 / 100.0;
        stack()
            .key("preview")
            .ax_id("preview")
            .ax(Role::Image)
            .label(format!("{} preview", self.presets[self.selected].name))
            .grow()
            .rounded(20)
            .clip()
            .shadow(CARD_SHADOW)
            .bg_gradient(Gradient::linear(
                165.0,
                &[
                    (0.0, rgb(0xffecd4)),
                    (0.45, rgb(0xe8d0d4)),
                    (1.0, rgb(0x71658f)),
                ],
            ))
            .child(
                image(&self.cover)
                    .key("print")
                    .absolute()
                    .inset(-54.0 * level * level)
                    .opacity(1.0 - 0.80 * (1.0 - level).powi(4))
                    .transition(Spring::SMOOTH),
            )
    }

    fn slider(&self, cx: &mut Cx) -> Node {
        const RADIUS: f32 = 10.0;
        let width = cx.rect("intensity").map_or(0.0, |r| r.w);
        let thumb = col()
            .absolute()
            .center_y()
            .right(-RADIUS)
            .w(2.0 * RADIUS)
            .h(2.0 * RADIUS)
            .rounded_full()
            .circular()
            .bg(BLUE)
            .border(3, Color::WHITE)
            .shadow(Shadow {
                color: rgba(0x18275f55),
                ..Shadow::SMALL
            });
        let fill = row()
            .w_frac(self.intensity as f32 / 100.0)
            .h_full()
            .rounded_full()
            .bg(BLUE)
            .child(thumb);
        row()
            .key("intensity")
            .ax_id("intensity")
            .ax(Role::Slider)
            .ax_value(self.intensity)
            .label(format!("Intensity {}%", self.intensity))
            .h(40)
            .px(RADIUS)
            .items_center()
            .cursor(Cursor::Pointer)
            .child(
                stack()
                    .grow()
                    .h(6)
                    .rounded_full()
                    .bg(rgb(0xe5e7ee))
                    .child(fill),
            )
            .on_drag(move |this: &mut Studio, e, _| {
                if width > 2.0 * RADIUS {
                    let fraction = (e.pos.x - RADIUS) / (width - 2.0 * RADIUS);
                    this.intensity = (fraction.clamp(0.0, 1.0) * 100.0).round() as u8;
                }
            })
    }

    fn controls(&self, cx: &mut Cx, compact: bool, row_height: f32) -> Node {
        let readout = row()
            .items_center()
            .justify_between()
            .child(button_label("Intensity", INK))
            .child(
                text(format!("{}%", self.intensity))
                    .size(15)
                    .weight(650)
                    .font(Font::TABULAR)
                    .color(BLUE),
            );
        let shuffle = secondary("shuffle", "Shuffle")
            .px(if compact { 12 } else { 18 })
            .gap(9)
            .child(icons::shuffle())
            .child(button_label("Shuffle", INK))
            .on_click(move |this: &mut Studio, _, cx| this.shuffle(row_height, cx));
        row()
            .h(if compact { 94 } else { 106 })
            .px(if compact { 15 } else { 26 })
            .gap(if compact { 18 } else { 36 })
            .items_center()
            .bg(Color::WHITE)
            .rounded(18)
            .border(1, HAIRLINE)
            .shadow(CARD_SHADOW)
            .child(
                col()
                    .grow()
                    .gap(4)
                    .pt(7)
                    .child(readout)
                    .child(self.slider(cx)),
            )
            .child(shuffle)
    }

    fn dialog(&self, name: &str, width: f32, focused: bool) -> Node {
        let input = input(name)
            .key("name")
            .ax_id("name")
            .label("Preset name")
            .placeholder("Preset name")
            .h(46)
            .px(13)
            .py(11)
            .size(16)
            .color(INK)
            .caret_color(BLUE)
            .rounded(10)
            .border(1, if focused { BLUE } else { HAIRLINE })
            .on_change(|this: &mut Studio, e, _| this.draft = Some(e.text.to_owned()));
        let cancel = secondary("cancel", "Cancel")
            .px(18)
            .child(button_label("Cancel", INK))
            .on_click(|this: &mut Studio, _, cx| this.cancel(cx));
        let create = primary("confirm", "Create")
            .px(18)
            .child(button_label("Create", Color::WHITE))
            .when(name.trim().is_empty(), |n| n.opacity(0.52))
            .on_click(|this: &mut Studio, _, cx| this.create(cx));
        col()
            .absolute()
            .inset(0)
            .items_center()
            .justify_center()
            .child(
                col()
                    .absolute()
                    .inset(0)
                    .bg(rgba(0x10132461))
                    .ax_hidden()
                    .on_click(|this: &mut Studio, _, cx| this.cancel(cx)),
            )
            .child(
                col()
                    .w((width - 32.0).min(420.0))
                    .p(24)
                    .gap(20)
                    .rounded(20)
                    .bg(Color::WHITE)
                    .shadow(Shadow::FLOAT)
                    .ax(Role::Group)
                    .label("Save preset")
                    .child(
                        text("Save preset")
                            .size(23)
                            .tracking(-0.6)
                            .bold()
                            .color(INK),
                    )
                    .child(input)
                    .child(row().justify_end().gap(10).child(cancel).child(create)),
            )
    }
}

fn button_label(title: &str, color: Color) -> Node {
    text(title).size(15).weight(600).color(color)
}

fn action(id: &str, label: &str) -> Node {
    row()
        .key(id)
        .ax_id(id)
        .label(label)
        .ax(Role::Button)
        .h(44)
        .items_center()
        .justify_center()
        .rounded(12)
        .cursor(Cursor::Pointer)
        .shadow(CARD_SHADOW)
}

fn primary(id: &str, label: &str) -> Node {
    action(id, label)
        .bg(BLUE)
        .hover(|n| n.bg(rgb(0x386aff)))
        .active(|n| n.bg(rgb(0x163fca)))
}

fn secondary(id: &str, label: &str) -> Node {
    action(id, label)
        .bg(Color::WHITE)
        .border(1, HAIRLINE)
        .hover(|n| n.bg(rgb(0xfafaff)))
        .active(|n| n.bg(rgb(0xe8eaf2)))
}

impl View for Studio {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let width = cx.window_size().w;
        let stacked = width < 720.0;
        let compact = width < 900.0;
        let row_height = if stacked { 48.0 } else { 58.0 };
        let desk = col()
            .grow()
            .px(if stacked {
                16
            } else if width < 1100.0 {
                24
            } else {
                36
            })
            .py(if stacked { 16 } else { 30 })
            .gap(if stacked { 14 } else { 22 })
            .child(self.header(compact))
            .child(self.preview())
            .child(self.controls(cx, compact, row_height));
        let body = row()
            .size_full()
            .when(stacked, Node::col_dir)
            .when(self.draft.is_some(), Node::ax_hidden)
            .child(self.library(stacked, row_height, cx.is_focused("search")))
            .child(desk);
        stack()
            .size_full()
            .bg(PAPER)
            .child(body)
            .child(
                self.draft
                    .as_deref()
                    .map(|name| self.dialog(name, width, cx.is_focused("name"))),
            )
            .on_key("cmd-k", |this: &mut Studio, _, cx| {
                if this.draft.is_none() {
                    cx.focus("search");
                }
            })
            .on_key("escape", |this: &mut Studio, _, cx| {
                if this.draft.is_none() && !this.query.is_empty() {
                    this.filter("", cx);
                }
                this.cancel(cx);
            })
            .when(self.draft.is_some(), |n| {
                n.on_key("enter", |this: &mut Studio, _, cx| this.create(cx))
            })
    }
}

pub fn setup(cx: &mut Cx) {
    let studio = cx.new(Studio::new());
    cx.window(Window::new("Spectrum").size(1280, 800), studio);
}

#[cfg(target_arch = "wasm32")]
coffee::app!(setup);
