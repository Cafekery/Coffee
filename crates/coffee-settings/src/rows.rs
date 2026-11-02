//! Sections and rows, and turning them into Coffee nodes.

use crate::metrics::*;
use crate::window::SettingsWindow;
use coffee::{AnyView, Color, Cx, Entity, Event, Gradient, Node, Role, native, row, col, stack, symbol, text};
use std::collections::HashMap;
use std::ops::RangeInclusive;

/// A card of rows.
pub struct Section<S> {
    pub(crate) title: Option<String>,
    pub(crate) footer: Option<String>,
    pub(crate) rows: Vec<Row<S>>,
}

impl<S: 'static> Default for Section<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: 'static> Section<S> {
    /// An empty section.
    pub fn new() -> Section<S> {
        Section { title: None, footer: None, rows: Vec::new() }
    }
    /// Sets the title above the card.
    pub fn title(mut self, title: &str) -> Section<S> {
        self.title = Some(title.to_string());
        self
    }
    /// Sets the footer below the card.
    pub fn footer(mut self, footer: &str) -> Section<S> {
        self.footer = Some(footer.to_string());
        self
    }
    /// Adds a row.
    pub fn row(mut self, row: Row<S>) -> Section<S> {
        self.rows.push(row);
        self
    }
}

type ToggleFn<S> = Box<dyn Fn(&mut S, bool, &mut Cx)>;
type PopupFn<S> = Box<dyn Fn(&mut S, usize, &mut Cx)>;
type SliderFn<S> = Box<dyn Fn(&mut S, f32, &mut Cx)>;
type FieldFn<S> = Box<dyn Fn(&mut S, &str, &mut Cx)>;
type PressFn<S> = Box<dyn Fn(&mut S, &mut Cx)>;

pub(crate) enum RowKind<S> {
    Toggle { on: bool, change: ToggleFn<S> },
    Popup { options: Vec<String>, selected: usize, change: PopupFn<S> },
    Slider { value: f32, range: RangeInclusive<f32>, change: SliderFn<S> },
    Field { text: String, change: FieldFn<S> },
    Button { label: String, press: PressFn<S> },
    Value { value: String },
    Link { page: String },
    Custom { control: Node },
    Content { content: Node },
}

/// One line of a section.
pub struct Row<S> {
    pub(crate) title: String,
    pub(crate) subtitle: Option<String>,
    pub(crate) icon: Option<(String, Color)>,
    pub(crate) detail: Option<String>,
    pub(crate) enabled: bool,
    pub(crate) kind: RowKind<S>,
}

impl<S: 'static> Row<S> {
    /// A switch row.
    pub fn toggle(title: &str, on: bool, change: impl Fn(&mut S, bool, &mut Cx) + 'static) -> Row<S> {
        Row { title: title.to_string(), subtitle: None, icon: None, detail: None, enabled: true, kind: RowKind::Toggle { on, change: Box::new(change) } }
    }
    /// A pop-up row.
    pub fn popup(title: &str, options: &[&str], selected: usize, change: impl Fn(&mut S, usize, &mut Cx) + 'static) -> Row<S> {
        Row {
            title: title.to_string(),
            subtitle: None,
            icon: None,
            detail: None,
            enabled: true,
            kind: RowKind::Popup { options: options.iter().map(|s| s.to_string()).collect(), selected, change: Box::new(change) },
        }
    }
    /// A slider row.
    pub fn slider(title: &str, value: f32, range: RangeInclusive<f32>, change: impl Fn(&mut S, f32, &mut Cx) + 'static) -> Row<S> {
        Row { title: title.to_string(), subtitle: None, icon: None, detail: None, enabled: true, kind: RowKind::Slider { value, range, change: Box::new(change) } }
    }
    /// A text field row. `change` runs with every keystroke and may get the same text again on Return, so store the text as given and trim or check it when you use it.
    pub fn field(title: &str, text: &str, change: impl Fn(&mut S, &str, &mut Cx) + 'static) -> Row<S> {
        Row {
            title: title.to_string(),
            subtitle: None,
            icon: None,
            detail: None,
            enabled: true,
            kind: RowKind::Field { text: text.to_string(), change: Box::new(change) },
        }
    }
    /// A push button row.
    pub fn button(title: &str, label: &str, press: impl Fn(&mut S, &mut Cx) + 'static) -> Row<S> {
        Row {
            title: title.to_string(),
            subtitle: None,
            icon: None,
            detail: None,
            enabled: true,
            kind: RowKind::Button { label: label.to_string(), press: Box::new(press) },
        }
    }
    /// A read-only value row.
    pub fn value(title: &str, value: &str) -> Row<S> {
        Row { title: title.to_string(), subtitle: None, icon: None, detail: None, enabled: true, kind: RowKind::Value { value: value.to_string() } }
    }
    /// A row that opens another page.
    pub fn link(title: &str, page: &str) -> Row<S> {
        Row { title: title.to_string(), subtitle: None, icon: None, detail: None, enabled: true, kind: RowKind::Link { page: page.to_string() } }
    }
    /// A row with the app's own control.
    pub fn custom(title: &str, control: Node) -> Row<S> {
        Row { title: title.to_string(), subtitle: None, icon: None, detail: None, enabled: true, kind: RowKind::Custom { control } }
    }
    /// A row the app draws itself across the whole card; the title only names it for search and keys.
    pub fn content(title: &str, content: Node) -> Row<S> {
        Row { title: title.to_string(), subtitle: None, icon: None, detail: None, enabled: true, kind: RowKind::Content { content } }
    }
    /// Sets a secondary line under the title.
    pub fn subtitle(mut self, subtitle: &str) -> Row<S> {
        self.subtitle = Some(subtitle.to_string());
        self
    }
    /// Sets an icon tile before the title.
    pub fn icon(mut self, symbol: &str, tint: Color) -> Row<S> {
        self.icon = Some((symbol.to_string(), tint));
        self
    }
    /// Sets secondary text before the control.
    pub fn detail(mut self, detail: &str) -> Row<S> {
        self.detail = Some(detail.to_string());
        self
    }
    /// Greys the row out and makes it take no input.
    pub fn enabled(mut self, enabled: bool) -> Row<S> {
        self.enabled = enabled;
        self
    }
}

pub(crate) struct BuiltRow {
    pub(crate) title: String,
    pub(crate) node: Node,
    pub(crate) link_page: Option<String>,
    pub(crate) text_key: Option<String>,
}

pub(crate) struct BuiltSection {
    pub(crate) title: Option<String>,
    pub(crate) footer: Option<String>,
    pub(crate) rows: Vec<BuiltRow>,
}

/// The size, corner radius and glyph size of an icon tile.
#[derive(Clone, Copy)]
pub(crate) struct TileSize {
    size: f32,
    radius: f32,
    glyph: f32,
}

/// A sidebar icon tile's sizes.
pub(crate) const SIDEBAR_TILE: TileSize = TileSize { size: ICON_TILE_SIZE, radius: ICON_TILE_RADIUS, glyph: ICON_GLYPH_SIZE };
/// A card row icon tile's sizes.
const CARD_TILE: TileSize = TileSize { size: CARD_ICON_TILE_SIZE, radius: CARD_ICON_TILE_RADIUS, glyph: CARD_ICON_GLYPH_SIZE };

pub(crate) fn icon_tile(name: &str, tint: Color, tile: TileSize) -> Node {
    row()
        .w(tile.size)
        .h(tile.size)
        .rounded(tile.radius)
        .bg(tint)
        .bg_gradient(Gradient::linear(TILE_GRADIENT_ANGLE, &[(TILE_GRADIENT_TOP, TILE_HIGHLIGHT), (TILE_GRADIENT_BOTTOM, TILE_GRADIENT_END)]))
        .items_center()
        .justify_center()
        .child(symbol(name).size(tile.glyph).weight(WEIGHT_SEMIBOLD).color(TILE_GLYPH))
}

pub(crate) fn build_sections<S: 'static>(page_id: &str, state: Entity<S>, sections: Vec<Section<S>>, look: Look) -> Vec<BuiltSection> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let mut built = Vec::with_capacity(sections.len());
    for section in sections {
        let mut rows = Vec::with_capacity(section.rows.len());
        for row in section.rows {
            let occurrence = {
                let count = counts.entry(row.title.clone()).or_insert(0);
                let at = *count;
                *count += 1;
                at
            };
            let key = format!("settings/row/{page_id}/{}/{occurrence}", row.title);
            rows.push(build_row(row, state, key, look));
        }
        built.push(BuiltSection { title: section.title, footer: section.footer, rows });
    }
    built
}

fn build_row<S: 'static>(entry: Row<S>, state: Entity<S>, key: String, look: Look) -> BuiltRow {
    let Row { title, subtitle, icon, detail, enabled, kind } = entry;
    let kind = match kind {
        RowKind::Content { content } => {
            let node = col()
                .w_full()
                .px(ROW_SIDE_PADDING)
                .pt(ROW_PADDING_TOP)
                .pb(ROW_PADDING_BOTTOM)
                .child(content.when(!enabled, |n| n.opacity(DISABLED_OPACITY)))
                .key(format!("{key}/row"));
            return BuiltRow { title, node: keep_keys(node), link_page: None, text_key: None };
        }
        other => other,
    };
    let dark = look.dark;
    let title_color = if enabled { TEXT.get(dark) } else { DISABLED_TEXT.get(dark) };
    let detail_color = if enabled { SECONDARY.get(dark) } else { DISABLED_TEXT.get(dark) };
    let has_subtitle = subtitle.is_some();
    let has_icon = icon.is_some();
    let is_link = matches!(kind, RowKind::Link { .. });
    let is_button = matches!(kind, RowKind::Button { .. });
    let is_custom = matches!(kind, RowKind::Custom { .. });
    let is_field = matches!(kind, RowKind::Field { .. });
    let title_line_control = matches!(kind, RowKind::Toggle { .. } | RowKind::Popup { .. } | RowKind::Slider { .. });
    let base_height = match &kind {
        RowKind::Toggle { .. } => ROW_TOGGLE_HEIGHT,
        RowKind::Popup { .. } => ROW_POPUP_HEIGHT,
        RowKind::Button { .. } => ROW_BUTTON_HEIGHT,
        RowKind::Link { .. } => ROW_LINK_HEIGHT,
        _ => ROW_MIN_HEIGHT,
    };
    let mut node = row().w_full().px(ROW_SIDE_PADDING).gap(ROW_GAP).items_center();
    if has_icon {
        node = node.pl(CARD_ICON_LEFT);
    }
    node = if has_subtitle {
        node.pt(ROW_PADDING_TOP).pb(ROW_PADDING_BOTTOM).min_h(base_height)
    } else if is_button {
        node.h(ROW_BUTTON_HEIGHT).pt(ROW_BUTTON_PADDING_TOP).pb(ROW_BUTTON_PADDING_BOTTOM)
    } else if is_custom {
        node.min_h(ROW_MIN_HEIGHT).py(CUSTOM_ROW_PADDING_Y)
    } else {
        node.h(base_height)
    };
    if let Some((name, tint)) = icon {
        node = node.child(
            icon_tile(&name, tint, CARD_TILE)
                .key(format!("{key}/icon"))
                .mr(CARD_ICON_GAP - ROW_GAP)
                .shrink(0.0)
                .when(!enabled, |n| n.opacity(DISABLED_OPACITY)),
        );
    }
    let title_key = format!("{key}/title");
    let fixed_title = is_field || matches!(kind, RowKind::Value { .. });
    let mut titles = col()
        .gap(ROW_TITLE_GAP)
        .shrink(if fixed_title { 0.0 } else { 1.0 })
        .child(
            text(&title)
                .key(&title_key)
                .size(ROW_TITLE_SIZE)
                .weight(WEIGHT_REGULAR)
                .color(title_color)
                .line_height(ROW_TITLE_LINE_HEIGHT)
                .truncate(),
        );
    if !is_field {
        titles = titles.grow();
    }
    if let Some(subtitle) = &subtitle {
        titles = titles.child(
            text(subtitle)
                .key(format!("{key}/subtitle"))
                .size(ROW_SUBTITLE_SIZE)
                .weight(WEIGHT_REGULAR)
                .color(SECONDARY.get(dark))
                .line_height(ROW_SUBTITLE_LINE_HEIGHT),
        );
    }
    node = node.child(titles);
    if let Some(detail) = &detail {
        node = node.child(text(detail).size(ROW_DETAIL_SIZE).weight(WEIGHT_REGULAR).color(detail_color).truncate().shrink(0.0));
    }
    let mut link_page = None;
    let mut text_key = None;
    let mut own_key = false;
    let mut custom_row = false;
    let control: Node = match kind {
        RowKind::Toggle { on, change } => {
            let st = state;
            native::small_switch(on)
                .key(&key)
                .label(&title)
                .w(SWITCH_WIDTH)
                .h(SWITCH_HEIGHT)
                .in_row()
                .shrink(0.0)
                .enabled(enabled)
                .on_change(move |_: &mut AnyView, e: &Event, cx: &mut Cx| {
                    if st.is_alive(cx) {
                        let value = e.value > 0.5;
                        st.update(cx, |s, cx| change(s, value, cx));
                    }
                })
        }
        RowKind::Popup { options, selected, change } => {
            let st = state;
            let labels: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
            let popup = native::popup(&labels, selected)
                .key(&key)
                .label(&title)
                .h(POPUP_HEIGHT)
                .in_row()
                .shrink(0.0)
                .enabled(enabled)
                .on_change(move |_: &mut AnyView, e: &Event, cx: &mut Cx| {
                    if st.is_alive(cx) {
                        let value = e.value.max(0.0).round() as usize;
                        st.update(cx, |s, cx| change(s, value, cx));
                    }
                });
            let badge_color = if enabled { TEXT.get(dark) } else { DISABLED_TEXT.get(dark) };
            let badge = row()
                .key(format!("{key}/badge"))
                .absolute()
                .right(POPUP_BADGE_RIGHT)
                .top(POPUP_BADGE_TOP)
                .w(POPUP_BADGE_WIDTH)
                .h(POPUP_BADGE_HEIGHT)
                .rounded(POPUP_BADGE_RADIUS)
                .bg(POPUP_BADGE_BG.get(dark))
                .items_center()
                .justify_center()
                .ax_hidden()
                .child(
                    symbol("chevron.up.chevron.down")
                        .size(POPUP_BADGE_GLYPH_SIZE)
                        .weight(WEIGHT_SEMIBOLD)
                        .color(badge_color),
                );
            let cover = stack().absolute().inset(0.0).hover(|n| n.opacity(0.0)).child(badge);
            stack().h(POPUP_HEIGHT).shrink(0.0).child(popup).child(cover)
        }
        RowKind::Slider { value, range, change } => {
            let st = state;
            native::slider(value, range)
                .key(&key)
                .label(&title)
                .w(SLIDER_WIDTH)
                .shrink(0.0)
                .enabled(enabled)
                .on_change(move |_: &mut AnyView, e: &Event, cx: &mut Cx| {
                    if st.is_alive(cx) {
                        let value = e.value;
                        st.update(cx, |s, cx| change(s, value, cx));
                    }
                })
        }
        RowKind::Field { text: value, change } => {
            let st = state;
            text_key = enabled.then(|| key.clone());
            native::field(&value)
                .key(&key)
                .label(&title)
                .grow()
                .h(ROW_FIELD_HEIGHT)
                .in_row()
                .shrink(0.0)
                .mr(-FIELD_RIGHT_OVERHANG)
                .enabled(enabled)
                .on_change(move |_: &mut AnyView, e: &Event, cx: &mut Cx| {
                    if st.is_alive(cx) {
                        st.update(cx, |s, cx| change(s, e.text, cx));
                    }
                })
        }
        RowKind::Button { label, press } => {
            let st = state;
            native::button(&label)
                .key(&key)
                .h(BUTTON_HEIGHT)
                .shrink(0.0)
                .enabled(enabled)
                .on_change(move |_: &mut AnyView, e: &Event, cx: &mut Cx| {
                    if e.value > 0.5 && st.is_alive(cx) {
                        st.update(cx, |s, cx| press(s, cx));
                    }
                })
        }
        RowKind::Value { value } => {
            own_key = true;
            text(&value).key(format!("{key}/value")).size(ROW_VALUE_SIZE).weight(WEIGHT_REGULAR).color(detail_color).truncate().shrink(1.0)
        }
        RowKind::Link { page } => {
            link_page = Some(page.clone());
            symbol("chevron.right")
                .key(format!("{key}/chevron"))
                .size(ROW_CHEVRON_SIZE)
                .weight(WEIGHT_SEMIBOLD)
                .color(detail_color)
                .shrink(0.0)
        }
        RowKind::Custom { control: custom } => {
            custom_row = true;
            custom.when(!enabled, |n| n.opacity(DISABLED_OPACITY))
        }
        RowKind::Content { .. } => unreachable!("content rows return before layout"),
    };
    let control = if has_subtitle && title_line_control {
        row().h(ROW_TITLE_HEIGHT).items_center().shrink(0.0).self_start().child(control)
    } else {
        control
    };
    node = node.child(control);
    if own_key {
        node = node.key(&key);
    } else if is_link {
        let page = link_page.clone().unwrap_or_default();
        node = node.key(&key).label(&title).ax(Role::Button);
        if enabled {
            node = node.on_click(move |w: &mut SettingsWindow, _e: &Event, cx: &mut Cx| w.open(&page, cx));
        }
    } else {
        node = node.key(format!("{key}/row"));
    }
    if custom_row {
        node = keep_keys(node);
    }
    BuiltRow { title, node, link_page, text_key }
}

pub(crate) fn keep_keys(node: Node) -> Node {
    node.on_key("tab", |w: &mut SettingsWindow, _e: &Event, cx: &mut Cx| {
        w.custom_tab = true;
        cx.propagate();
    })
    .on_key("shift-tab", |w: &mut SettingsWindow, _e: &Event, cx: &mut Cx| {
        w.custom_tab = true;
        cx.propagate();
    })
    .on_key("up", |_: &mut AnyView, _e: &Event, _cx: &mut Cx| {})
    .on_key("down", |_: &mut AnyView, _e: &Event, _cx: &mut Cx| {})
}
