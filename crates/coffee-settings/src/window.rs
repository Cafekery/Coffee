//! The settings window view: sidebar, toolbar, navigation and search.

use crate::metrics::*;
use crate::rows::{BuiltSection, SIDEBAR_TILE, icon_tile, keep_keys};
use crate::{OnKeyFn, Page, PageBody, PageChangeFn, Settings, User, UserFn};
use coffee::*;

const ROOT_KEY: &str = "settings/root";
const SEARCH_KEY: &str = "settings/search";
const USER_KEY: &str = "settings/user";
const BACK_KEY: &str = "settings/back";
const FORWARD_KEY: &str = "settings/forward";
const TITLE_KEY: &str = "settings/title";
const SIDEBAR_GLASS_KEY: &str = "settings/sidebar-glass";
const CAPSULE_DIVIDER_KEY: &str = "settings/capsule-divider";
const BAR_LINE_KEY: &str = "settings/bar-line";
const NO_RESULTS_SYMBOL_KEY: &str = "settings/no-results/symbol";
const NO_RESULTS_TITLE_KEY: &str = "settings/no-results/title";
const NO_RESULTS_HINT_KEY: &str = "settings/no-results/hint";
const SIDEBAR_SCROLL_KEY: &str = "settings/sidebar";
const USER_AVATAR_KEY: &str = "settings/user/avatar";

fn detail_key(id: &str) -> String {
    format!("settings/detail/{id}")
}

fn sidebar_key(id: &str) -> String {
    format!("settings/sidebar/{id}")
}

fn hit_key(id: &str, hit: usize) -> String {
    format!("{}/hit/{}", sidebar_key(id), hit)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Choice {
    User,
    Page(usize),
    Hit(usize),
    None,
}

enum SearchEntry {
    Page(usize),
    Hit { page: usize, title: String },
}

#[derive(Clone, Copy)]
struct Place {
    page: usize,
    sidebar: Choice,
}

pub(crate) struct SettingsWindow {
    user: Option<UserFn>,
    pages: Vec<Page>,
    subpages: Vec<Page>,
    gaps: Vec<bool>,
    current: usize,
    sidebar: Choice,
    back_stack: Vec<Place>,
    forward_stack: Vec<Place>,
    query: String,
    text_keys: Vec<String>,
    visible_rows: Vec<(Choice, f32, f32)>,
    hit: Option<usize>,
    enter_results: bool,
    hit_pages: Vec<usize>,
    hover_back: bool,
    hover_forward: bool,
    user_page: Option<String>,
    pub(crate) custom_tab: bool,
    on_page: Option<PageChangeFn>,
    shown: Vec<bool>,
    told: Option<usize>,
    on_keys: Vec<(String, OnKeyFn)>,
}

impl SettingsWindow {
    pub(crate) fn new(settings: Settings, start: Option<&str>) -> SettingsWindow {
        let Settings { title: _, user, pages, subpages, gaps, pending_gap: _, on_page, on_keys, activate: _ } = settings;
        let find = |id: &str| -> Option<usize> {
            if let Some(i) = pages.iter().position(|p| p.id == id) {
                Some(i)
            } else {
                subpages.iter().position(|p| p.id == id).map(|i| pages.len() + i)
            }
        };
        let (current, sidebar) = match start {
            Some(id) => {
                let Some(index) = find(id) else { panic!("settings: unknown page id {id:?}") };
                (index, if index < pages.len() { Choice::Page(index) } else { Choice::None })
            }
            None => (0, if pages.is_empty() { Choice::None } else { Choice::Page(0) }),
        };
        SettingsWindow {
            user,
            pages,
            subpages,
            gaps,
            current,
            sidebar,
            back_stack: Vec::new(),
            forward_stack: Vec::new(),
            query: String::new(),
            text_keys: Vec::new(),
            visible_rows: Vec::new(),
            hit: None,
            enter_results: false,
            hit_pages: Vec::new(),
            hover_back: false,
            hover_forward: false,
            user_page: None,
            custom_tab: false,
            on_page,
            shown: Vec::new(),
            told: None,
            on_keys,
        }
    }

    fn total(&self) -> usize {
        self.pages.len() + self.subpages.len()
    }

    fn page_at(&self, index: usize) -> Option<&Page> {
        if index < self.pages.len() { self.pages.get(index) } else { self.subpages.get(index - self.pages.len()) }
    }

    fn page_index(&self, id: &str) -> Option<usize> {
        if let Some(i) = self.pages.iter().position(|p| p.id == id) {
            Some(i)
        } else {
            self.subpages.iter().position(|p| p.id == id).map(|i| self.pages.len() + i)
        }
    }

    pub(crate) fn open(&mut self, id: &str, cx: &mut Cx) {
        let Some(index) = self.page_index(id) else { panic!("settings: unknown page id {id:?}") };
        if index == self.current && self.current < self.total() {
            return;
        }
        let selection = if index < self.pages.len() { Choice::Page(index) } else { self.sidebar };
        self.visit(index, selection, cx);
    }

    fn open_user(&mut self, id: &str, cx: &mut Cx) {
        let Some(index) = self.page_index(id) else { panic!("settings: unknown page id {id:?}") };
        let selection = if index < self.pages.len() { Choice::Page(index) } else { Choice::User };
        if index == self.current && self.current < self.total() {
            self.sidebar = selection;
            return;
        }
        self.visit(index, selection, cx);
    }

    fn visit(&mut self, index: usize, sidebar: Choice, cx: &mut Cx) {
        self.back_stack.push(Place { page: self.current, sidebar: self.sidebar });
        self.forward_stack.clear();
        self.current = index;
        self.sidebar = sidebar;
        if let Some(id) = self.page_at(index).map(|p| p.id.clone()) {
            cx.scroll_to(&detail_key(&id), pt(0.0, 0.0), false);
        }
    }

    fn page_changed(&self) {
        let Some(on_page) = &self.on_page else { return };
        let Some(id) = self.page_at(self.current).map(|p| p.id.clone()) else { return };
        let on_page = on_page.clone();
        coffee::on_main(move |cx| on_page(&id, cx));
    }

    fn check_links(&self, sections: &[BuiltSection]) {
        for section in sections {
            for row in &section.rows {
                if let Some(id) = &row.link_page
                    && self.page_index(id).is_none()
                {
                    panic!("settings: link row names unknown page {id:?}");
                }
            }
        }
    }

    fn place_shown(&self, place: &Place) -> bool {
        self.shown.get(place.page).copied().unwrap_or(false) && place.page != self.current
    }

    fn can_go_back(&self) -> bool {
        self.back_stack.iter().any(|place| self.place_shown(place))
    }

    fn can_go_forward(&self) -> bool {
        self.forward_stack.iter().any(|place| self.place_shown(place))
    }

    fn go_back(&mut self) {
        self.back_stack.retain(|place| self.shown.get(place.page).copied().unwrap_or(false) && place.page != self.current);
        if let Some(prev) = self.back_stack.pop() {
            self.forward_stack.push(Place { page: self.current, sidebar: self.sidebar });
            self.current = prev.page;
            self.sidebar = prev.sidebar;
        }
    }

    fn go_forward(&mut self) {
        self.forward_stack.retain(|place| self.shown.get(place.page).copied().unwrap_or(false) && place.page != self.current);
        if let Some(next) = self.forward_stack.pop() {
            self.back_stack.push(Place { page: self.current, sidebar: self.sidebar });
            self.current = next.page;
            self.sidebar = next.sidebar;
        }
    }

    fn clear_search(&mut self) {
        if !self.query.is_empty() {
            self.query.clear();
        }
        self.hit = None;
    }

    fn open_sidebar(&mut self, id: &str, cx: &mut Cx) {
        self.hit = None;
        let Some(index) = self.page_index(id) else { panic!("settings: unknown page id {id:?}") };
        if index == self.current && self.current < self.total() && index < self.pages.len() {
            self.sidebar = Choice::Page(index);
            return;
        }
        self.open(id, cx);
    }

    fn open_result(&mut self, page: usize, hit: usize, cx: &mut Cx) {
        self.hit = Some(hit);
        let selection = if page < self.pages.len() { Choice::Page(page) } else { self.sidebar };
        if page == self.current && self.current < self.total() {
            return;
        }
        self.visit(page, selection, cx);
    }

    fn text_focused(&self, cx: &mut Cx) -> bool {
        self.text_keys.iter().any(|key| cx.is_focused(key))
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Cx) {
        if self.visible_rows.is_empty() {
            return;
        }
        let selected = self.hit.map_or(self.sidebar, Choice::Hit);
        let at = self.visible_rows.iter().position(|&(choice, _, _)| choice == selected);
        let target = match at {
            Some(pos) => {
                let next = (pos as isize + delta).clamp(0, self.visible_rows.len() as isize - 1) as usize;
                if next == pos {
                    return;
                }
                next
            }
            None => {
                if delta > 0 {
                    0
                } else {
                    self.visible_rows.len() - 1
                }
            }
        };
        self.select_row(target, cx);
    }

    fn select_row(&mut self, target: usize, cx: &mut Cx) {
        let (choice, top, bottom) = self.visible_rows[target];
        match choice {
            Choice::User => {
                self.hit = None;
                if let Some(id) = self.user_page.clone() {
                    self.open_user(&id, cx);
                }
            }
            Choice::Page(index) => {
                self.hit = None;
                if index == self.current && self.current < self.total() {
                    self.sidebar = Choice::Page(index);
                } else {
                    self.visit(index, Choice::Page(index), cx);
                }
            }
            Choice::Hit(n) => {
                if let Some(&page) = self.hit_pages.get(n) {
                    self.open_result(page, n, cx);
                }
            }
            Choice::None => {}
        }
        self.reveal_row(top, bottom, cx);
    }

    fn select_from_search(&mut self, cx: &mut Cx) {
        if self.visible_rows.is_empty() {
            return;
        }
        if !self.query.is_empty() && self.hit.is_none() {
            self.select_row(0, cx);
        } else {
            self.move_selection(1, cx);
        }
        cx.focus(ROOT_KEY);
    }

    fn reveal_row(&self, top: f32, bottom: f32, cx: &mut Cx) {
        let scroll = cx.scroll(SIDEBAR_SCROLL_KEY);
        let view_h = scroll.viewport.h;
        if view_h <= 0.0 {
            return;
        }
        let offset = scroll.offset.y;
        let margin = SIDEBAR_SCROLL_MARGIN;
        let mut y = offset;
        if top < offset + margin {
            y = top - margin;
        } else if bottom > offset + view_h - margin {
            y = bottom - view_h + margin;
        }
        let max = (scroll.content.h - view_h).max(0.0);
        let y = y.clamp(0.0, max);
        if (y - offset).abs() > f32::EPSILON {
            cx.scroll_to(SIDEBAR_SCROLL_KEY, pt(0.0, y), true);
        }
    }

    fn sidebar_page(&self, index: usize, selected: bool, badge: Option<&str>, look: Look) -> Node {
        let page = &self.pages[index];
        let dark = look.dark;
        let badge = badge.filter(|badge| !badge.is_empty());
        let label = match badge {
            Some(badge) => format!("{}, {}", page.title, badge),
            None => page.title.clone(),
        };
        let mut node = row()
            .w_full()
            .h(SIDEBAR_ROW_HEIGHT)
            .pl(SIDEBAR_ROW_LEADING)
            .pr(SIDEBAR_ROW_TRAILING)
            .gap(SIDEBAR_ROW_GAP)
            .items_center()
            .rounded(SIDEBAR_ROW_RADIUS)
            .key(sidebar_key(&page.id))
            .label(&label)
            .ax_selected(selected);
        let text_color = if look.key { SIDEBAR_TEXT.get(dark) } else { SECONDARY.get(dark) };
        let weight = if selected { WEIGHT_SEMIBOLD } else { WEIGHT_REGULAR };
        if selected {
            let fill = if look.key { SELECTION.get(dark) } else { INACTIVE_SELECTION.get(dark) };
            node = node.bg(fill);
        }
        let id = page.id.clone();
        node = node
            .on_click(move |w: &mut SettingsWindow, _e: &Event, cx: &mut Cx| w.open_sidebar(&id, cx))
            .child(icon_tile(&page.symbol, page.tint, SIDEBAR_TILE))
            .child(text(&page.title).size(SIDEBAR_TEXT_SIZE).weight(weight).color(text_color).grow().truncate());
        if let Some(badge) = badge {
            node = node.child(badge_node(&page.id, badge, look));
        }
        node
    }

    fn search_hit(&self, page_index: usize, title: &str, hit_index: usize, selected: bool, look: Look) -> Node {
        let page = &self.pages[page_index];
        let dark = look.dark;
        let key = hit_key(&page.id, hit_index);
        let title_color = if look.key { SIDEBAR_TEXT.get(dark) } else { SECONDARY.get(dark) };
        let weight = if selected { WEIGHT_SEMIBOLD } else { WEIGHT_REGULAR };
        let mut node = row()
            .w_full()
            .py(RESULT_PADDING_Y)
            .pl(SIDEBAR_ROW_LEADING)
            .pr(SIDEBAR_ROW_TRAILING)
            .gap(SIDEBAR_ROW_GAP)
            .items_start()
            .rounded(SIDEBAR_ROW_RADIUS)
            .key(&key)
            .label(format!("{title}, {}", page.title))
            .ax_selected(selected);
        if selected {
            node = node.bg(if look.key { SELECTION.get(dark) } else { INACTIVE_SELECTION.get(dark) });
        }
        node = node
            .on_click(move |w: &mut SettingsWindow, _e: &Event, cx: &mut Cx| w.open_result(page_index, hit_index, cx))
            .child(
                icon_tile(&page.symbol, page.tint, SIDEBAR_TILE)
                    .key(format!("{key}/icon"))
                    .mt(-RESULT_ICON_RAISE)
                    .shrink(0.0),
            )
            .child(
                col()
                    .grow()
                    .max_w(RESULT_TEXT_WIDTH)
                    .gap(RESULT_LINE_GAP)
                    .child(
                        text(title)
                            .key(format!("{key}/title"))
                            .size(SIDEBAR_TEXT_SIZE)
                            .weight(weight)
                            .color(title_color)
                            .line_height(SIDEBAR_TEXT_LINE_HEIGHT),
                    )
                    .child(
                        text(&page.title)
                            .key(format!("{key}/page"))
                            .size(SIDEBAR_TEXT_SIZE)
                            .weight(WEIGHT_REGULAR)
                            .color(SIDEBAR_DETAIL.get(dark))
                            .line_height(RESULT_PAGE_TITLE_LINE_HEIGHT)
                            .truncate(),
                    ),
            );
        node
    }

    fn capsule(&self, look: Look) -> Node {
        let dark = look.dark;
        let color = CAPSULE_GLYPH.get(dark);
        let can_back = self.can_go_back();
        let mut back = stack()
            .w(BACK_BUTTON_WIDTH)
            .h_full()
            .pl(CAPSULE_GLYPH_INSET)
            .items_center()
            .key(BACK_KEY)
            .label("Go Back")
            .ax(Role::Button);
        if can_back {
            if self.hover_back {
                back = back.child(row().w(HOVER_CIRCLE_SIZE).h(HOVER_CIRCLE_SIZE).rounded(HOVER_CIRCLE_RADIUS).bg(HOVER_CIRCLE.get(dark)));
            }
            back = back
                .child(symbol("chevron.left").key(format!("{BACK_KEY}/chevron")).size(BACK_GLYPH_SIZE).weight(WEIGHT_REGULAR).color(color))
                .on_click(|w: &mut SettingsWindow, _e: &Event, _cx: &mut Cx| w.go_back())
                .on_hover(|w: &mut SettingsWindow, e: &Event, _cx: &mut Cx| {
                    let on = e.value > 0.5;
                    if w.hover_back != on {
                        w.hover_back = on;
                    }
                });
        } else {
            back = back
                .opacity(if dark { BACK_DISABLED_OPACITY_DARK } else { BACK_DISABLED_OPACITY_LIGHT })
                .child(symbol("chevron.left").key(format!("{BACK_KEY}/chevron")).size(BACK_GLYPH_SIZE).weight(WEIGHT_REGULAR).color(color));
        }
        let can_forward = self.can_go_forward();
        let mut forward = stack()
            .w(FORWARD_BUTTON_WIDTH)
            .h_full()
            .pl(CAPSULE_GLYPH_INSET)
            .items_center()
            .key(FORWARD_KEY)
            .label("Go Forward")
            .ax(Role::Button);
        if can_forward {
            if self.hover_forward {
                forward = forward.child(row().w(HOVER_CIRCLE_SIZE).h(HOVER_CIRCLE_SIZE).rounded(HOVER_CIRCLE_RADIUS).bg(HOVER_CIRCLE.get(dark)));
            }
            forward = forward
                .child(symbol("chevron.right").key(format!("{FORWARD_KEY}/chevron")).size(BACK_GLYPH_SIZE).weight(WEIGHT_REGULAR).color(color))
                .on_click(|w: &mut SettingsWindow, _e: &Event, _cx: &mut Cx| w.go_forward())
                .on_hover(|w: &mut SettingsWindow, e: &Event, _cx: &mut Cx| {
                    let on = e.value > 0.5;
                    if w.hover_forward != on {
                        w.hover_forward = on;
                    }
                });
        } else {
            forward = forward
                .opacity(if dark { BACK_DISABLED_OPACITY_DARK } else { BACK_DISABLED_OPACITY_LIGHT })
                .child(symbol("chevron.right").key(format!("{FORWARD_KEY}/chevron")).size(BACK_GLYPH_SIZE).weight(WEIGHT_REGULAR).color(color));
        }
        let show_divider = !((can_back && self.hover_back) || (can_forward && self.hover_forward));
        let mut buttons = row().above_native().size_full().items_center().child(back).child(forward);
        if show_divider {
            buttons = buttons.child(
                row()
                    .key(CAPSULE_DIVIDER_KEY)
                    .absolute()
                    .left(CAPSULE_DIVIDER_X)
                    .top(CAPSULE_DIVIDER_TOP)
                    .w(CAPSULE_DIVIDER_WIDTH)
                    .h(CAPSULE_DIVIDER_HEIGHT)
                    .bg(CAPSULE_DIVIDER.get(dark))
                    .ax_hidden()
                    .passthrough(),
            );
        }
        stack()
            .w(BACK_CAPSULE_WIDTH)
            .h(BACK_CAPSULE_HEIGHT)
            .child(native::glass(BACK_CAPSULE_RADIUS).size_full())
            .child(buttons)
    }
}

impl View for SettingsWindow {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let look = Look { dark: cx.is_dark(), key: cx.is_key_window() };
        let mut shown = Vec::with_capacity(self.total());
        for page in self.pages.iter().chain(self.subpages.iter()) {
            shown.push(match &page.visible {
                Some(visible) => visible(cx),
                None => true,
            });
        }
        self.shown = shown;
        if self.current >= self.total() || !self.shown.get(self.current).copied().unwrap_or(false) {
            let restored = loop {
                let Some(entry) = self.back_stack.pop() else { break None };
                if self.shown.get(entry.page).copied().unwrap_or(false) {
                    break Some(entry);
                }
            };
            if let Some(entry) = restored {
                self.current = entry.page;
                self.sidebar = entry.sidebar;
            } else if let Some(index) = (0..self.pages.len()).find(|&index| self.shown.get(index).copied().unwrap_or(false)) {
                self.current = index;
                self.sidebar = Choice::Page(index);
            } else {
                self.current = self.total();
                self.sidebar = Choice::None;
            }
        }
        match self.told {
            None => self.told = Some(self.current),
            Some(told) if told != self.current => {
                self.told = Some(self.current);
                self.page_changed();
            }
            _ => {}
        }
        let user = self.user.as_ref().map(|f| f(cx));
        let searching = !self.query.is_empty();
        let needle = self.query.to_lowercase();

        let mut text_keys = vec![SEARCH_KEY.to_string()];
        let current_sections = match self.page_at(self.current).map(|page| &page.render) {
            Some(PageBody::Sections(render)) => {
                let sections = render(cx, look);
                self.check_links(&sections);
                for section in &sections {
                    for row in &section.rows {
                        if let Some(key) = &row.text_key {
                            text_keys.push(key.clone());
                        }
                    }
                }
                sections
            }
            _ => Vec::new(),
        };
        self.text_keys = text_keys;
        if let Some(user) = &user
            && let Some(id) = &user.page
            && self.page_index(id).is_none()
        {
            panic!("settings: user row names unknown page {id:?}");
        }
        let user_page = user.as_ref().and_then(|u| u.page.clone());
        let user_page_index = user_page.as_ref().and_then(|id| self.page_index(id));
        self.user_page = user_page;
        let user_selected = self.sidebar == Choice::User && user_page_index == Some(self.current) && self.current < self.total();

        let mut entries: Vec<SearchEntry> = Vec::new();
        if searching {
            for (index, page) in self.pages.iter().enumerate() {
                if !self.shown.get(index).copied().unwrap_or(false) {
                    continue;
                }
                if page.title.to_lowercase().contains(&needle) {
                    entries.push(SearchEntry::Page(index));
                }
                let titles: Vec<String> = if index == self.current && self.current < self.pages.len() {
                    current_sections
                        .iter()
                        .flat_map(|section| section.rows.iter())
                        .filter(|row| !row.title.is_empty() && row.title.to_lowercase().contains(&needle))
                        .map(|row| row.title.clone())
                        .collect()
                } else {
                    match &page.render {
                        PageBody::Sections(render) => {
                            let sections = render(cx, look);
                            self.check_links(&sections);
                            sections
                                .iter()
                                .flat_map(|section| section.rows.iter())
                                .filter(|row| !row.title.is_empty() && row.title.to_lowercase().contains(&needle))
                                .map(|row| row.title.clone())
                                .collect()
                        }
                        PageBody::Custom(_) => Vec::new(),
                    }
                };
                for title in titles {
                    entries.push(SearchEntry::Hit { page: index, title });
                }
            }
        } else {
            for index in 0..self.pages.len() {
                if self.shown.get(index).copied().unwrap_or(false) {
                    entries.push(SearchEntry::Page(index));
                }
            }
        }
        let has_results = !entries.is_empty();
        let first_is_hit = searching && matches!(entries.first(), Some(SearchEntry::Hit { .. }));

        let mut group_gap = vec![false; self.pages.len()];
        if !searching {
            let mut group = false;
            for (index, slot) in group_gap.iter_mut().enumerate() {
                if self.gaps.get(index).copied().unwrap_or(false) {
                    group = true;
                }
                if !self.shown.get(index).copied().unwrap_or(false) {
                    continue;
                }
                *slot = group;
                group = false;
            }
        }

        let mut list_children: Vec<Node> = Vec::new();
        let mut geometry: Vec<(Choice, f32, f32)> = Vec::new();
        let mut hit_pages: Vec<usize> = Vec::new();
        let mut y = 0.0;
        let mut child_count = 0usize;
        if let Some(user) = &user
            && !searching
        {
            list_children.push(user_row(user, user_selected, look));
            if user_page_index.is_some() {
                geometry.push((Choice::User, 0.0, USER_ROW_HEIGHT));
            }
            y += USER_ROW_HEIGHT;
            child_count += 1;
        }
        for entry in entries {
            match entry {
                SearchEntry::Page(index) => {
                    let after_user = child_count == 1 && user.is_some() && !searching;
                    let requested_gap = if searching { false } else { group_gap[index] };
                    let gap = if child_count > 0 && (requested_gap || after_user) { SIDEBAR_GROUP_GAP } else { SIDEBAR_LIST_GAP };
                    let top = y + gap;
                    let bottom = top + SIDEBAR_ROW_HEIGHT;
                    let selected = self.sidebar == Choice::Page(index) && (!searching || self.hit.is_none());
                    let badge = self.pages[index].badge.as_ref().and_then(|badge| badge(cx));
                    list_children.push(self.sidebar_page(index, selected, badge.as_deref(), look).mt(gap));
                    geometry.push((Choice::Page(index), top, bottom));
                    y = bottom;
                    child_count += 1;
                }
                SearchEntry::Hit { page, title } => {
                    let hit_index = hit_pages.len();
                    hit_pages.push(page);
                    let selected = self.hit == Some(hit_index);
                    let top = y;
                    let key = hit_key(&self.pages[page].id, hit_index);
                    let bottom = top + cx.rect(&key).map_or(RESULT_ROW_HEIGHT, |r| r.h);
                    list_children.push(self.search_hit(page, &title, hit_index, selected, look));
                    geometry.push((Choice::Hit(hit_index), top, bottom));
                    y = bottom;
                    child_count += 1;
                }
            }
        }
        self.hit_pages = hit_pages;
        self.visible_rows = geometry;
        if std::mem::take(&mut self.enter_results) {
            let entity = cx.entity::<SettingsWindow>();
            on_main(move |cx| {
                if entity.is_alive(cx) {
                    entity.update(cx, |w, cx| w.select_from_search(cx));
                }
            });
        }
        let no_results = searching && !has_results;
        if no_results {
            let window_h = cx.window_size().h;
            let list_top = TRAFFIC_LIGHTS_SPACE + SEARCH_HEIGHT + SEARCH_BOTTOM_PADDING;
            let holder_h = (window_h - list_top - SIDEBAR_LIST_BOTTOM_PADDING).max(0.0);
            let block = col()
                .w_full()
                .items_center()
                .mt(NO_RESULTS_OFFSET)
                .child(
                    symbol("magnifyingglass")
                        .key(NO_RESULTS_SYMBOL_KEY)
                        .size(NO_RESULTS_SYMBOL_SIZE)
                        .weight(WEIGHT_REGULAR)
                        .color(NO_RESULTS_SYMBOL.get(look.dark))
                        .ax_hidden(),
                )
                .child(
                    text(format!("No Results for \u{201c}{}\u{201d}", self.query))
                        .key(NO_RESULTS_TITLE_KEY)
                        .size(NO_RESULTS_TEXT_SIZE)
                        .weight(WEIGHT_BOLD)
                        .color(NO_RESULTS_TITLE.get(look.dark))
                        .line_height(NO_RESULTS_LINE_HEIGHT)
                        .text_center()
                        .w_full()
                        .mt(NO_RESULTS_SYMBOL_GAP),
                )
                .child(
                    text("Check the spelling or try a new search.")
                        .key(NO_RESULTS_HINT_KEY)
                        .size(NO_RESULTS_TEXT_SIZE)
                        .weight(WEIGHT_REGULAR)
                        .color(SECONDARY.get(look.dark))
                        .line_height(NO_RESULTS_LINE_HEIGHT)
                        .text_center()
                        .max_w(NO_RESULTS_HINT_WIDTH)
                        .mt(NO_RESULTS_TEXT_GAP),
                );
            list_children.push(col().w_full().min_h(holder_h).items_center().justify_center().child(block));
        }
        let list = col().w_full().px(SIDEBAR_SIDE_PADDING).pb(SIDEBAR_LIST_BOTTOM_PADDING).children(list_children);
        let scroll = col()
            .grow()
            .w_full()
            .scroll_y()
            .key(SIDEBAR_SCROLL_KEY)
            .indicators()
            .child(list);
        let search_gap = if first_is_hit { SEARCH_BOTTOM_PADDING - SEARCH_HIT_LIFT } else { SEARCH_BOTTOM_PADDING };
        let search = row().w_full().h(SEARCH_HEIGHT).px(SIDEBAR_SIDE_PADDING).mb(search_gap).child(
            native::large_search_field(&self.query)
                .key(SEARCH_KEY)
                .label("Search")
                .grow()
                .h(SEARCH_HEIGHT)
                .on_change(|w: &mut SettingsWindow, e: &Event, _cx: &mut Cx| {
                    if w.query.as_str() != e.text {
                        w.query = e.text.to_string();
                        w.hit = None;
                    }
                    if e.value < 0.0 {
                        w.enter_results = true;
                    }
                }),
        );
        let overlay = col()
            .size_full()
            .child(col().w_full().h(TRAFFIC_LIGHTS_SPACE).titlebar_drag())
            .child(search)
            .child(scroll);
        let sidebar = stack()
            .w(SIDEBAR_WIDTH)
            .child(native::sidebar_glass().key(SIDEBAR_GLASS_KEY).absolute().inset(0.0))
            .child(overlay.above_native().size_full());

        let page = self.page_at(self.current);
        let title = page.map(|p| p.title.clone());
        let detail_scroll_key = page.map(|p| detail_key(&p.id)).unwrap_or_else(|| detail_key(""));
        let custom_page = matches!(page.map(|p| &p.render), Some(PageBody::Custom(_)));
        let scrolled = cx.scroll(&detail_scroll_key).offset.y > BAR_SCROLL_THRESHOLD;
        let bar_line = !look.key || (!custom_page && scrolled);
        let bar_fill = if !look.key && look.dark {
            Some(if scrolled { BAR_SCROLL_FILL } else { BAR_INACTIVE_FILL })
        } else if !custom_page && scrolled && look.dark {
            Some(BAR_SCROLL_FILL)
        } else {
            None
        };
        let line_color = if look.dark { if scrolled { BAR_SCROLL_FILL } else { BAR_INACTIVE_FILL } } else { BAR_LINE };
        let title_color = if look.key { DETAIL_TITLE.get(look.dark) } else { DETAIL_TITLE_INACTIVE.get(look.dark) };
        let mut bar = row()
            .h(DETAIL_BAR_HEIGHT)
            .w_full()
            .pl(DETAIL_BAR_LEADING)
            .pr(CONTENT_PADDING)
            .gap(DETAIL_BAR_GAP)
            .items_center()
            .titlebar_drag();
        if let Some(fill) = bar_fill {
            bar = bar.bg(fill);
        }
        bar = bar
            .child(self.capsule(look))
            .child(text(title.unwrap_or_default()).key(TITLE_KEY).size(DETAIL_TITLE_SIZE).weight(WEIGHT_SEMIBOLD).color(title_color).grow().truncate());
        let body = match page.map(|p| &p.render) {
            Some(PageBody::Custom(custom)) => {
                let node = custom(cx);
                let wrapper = col()
                    .grow()
                    .w_full()
                    .min_h(0.0)
                    .key(&detail_scroll_key)
                    .clip()
                    .child(node.grow().w_full().min_h(0.0));
                keep_keys(wrapper)
            }
            _ => {
                let mut content = col().w_full().pl(CONTENT_PADDING).pr(CONTENT_PADDING).pt(CONTENT_TOP_PADDING).pb(CONTENT_BOTTOM_PADDING);
                let detail_page_id = page.map(|p| p.id.as_str()).unwrap_or("");
                for (index, section) in current_sections.into_iter().enumerate() {
                    let gap = if index == 0 { 0.0 } else if section.title.is_some() { SECTION_TITLED_GAP } else { SECTION_GAP };
                    let card_key = format!("settings/card/{detail_page_id}/{index}");
                    content = content.child(section_node(section, card_key, look).mt(gap));
                }
                col()
                    .grow()
                    .w_full()
                    .scroll_y()
                    .key(&detail_scroll_key)
                    .indicators()
                    .on_scroll(|_: &mut SettingsWindow, _e: &Event, _cx: &mut Cx| {})
                    .child(content)
            }
        };
        let mut detail = stack().grow().child(col().w_full().h_full().child(bar).child(body));
        if bar_line {
            detail = detail.child(
                row()
                    .key(BAR_LINE_KEY)
                    .absolute()
                    .left(0.0)
                    .top(DETAIL_BAR_HEIGHT)
                    .w_full()
                    .h(BAR_LINE_HEIGHT)
                    .bg(line_color)
                    .ax_hidden()
                    .passthrough(),
            );
        }
        let root = row()
            .size_full()
            .key(ROOT_KEY)
            .on_key("up", |w: &mut SettingsWindow, _e: &Event, cx: &mut Cx| {
                if !w.text_focused(cx) {
                    w.move_selection(-1, cx);
                }
            })
            .on_key("down", |w: &mut SettingsWindow, _e: &Event, cx: &mut Cx| {
                if !w.text_focused(cx) {
                    w.move_selection(1, cx);
                }
            })
            .on_key("cmd-[", |w: &mut SettingsWindow, _e: &Event, _cx: &mut Cx| w.go_back())
            .on_key("cmd-]", |w: &mut SettingsWindow, _e: &Event, _cx: &mut Cx| w.go_forward())
            .on_key("cmd-f", |_w: &mut SettingsWindow, _e: &Event, cx: &mut Cx| cx.focus(SEARCH_KEY))
            .on_key("tab", |w: &mut SettingsWindow, _e: &Event, cx: &mut Cx| {
                if std::mem::take(&mut w.custom_tab) {
                    cx.propagate();
                } else {
                    cx.focus(SEARCH_KEY);
                }
            })
            .on_key("shift-tab", |w: &mut SettingsWindow, _e: &Event, cx: &mut Cx| {
                if std::mem::take(&mut w.custom_tab) {
                    cx.propagate();
                } else if let Some(key) = w.text_keys.last() {
                    cx.focus(key);
                }
            })
            .on_key("escape", |w: &mut SettingsWindow, _e: &Event, _cx: &mut Cx| w.clear_search())
            .child(sidebar)
            .child(detail);
        let mut outer = col().size_full().child(root);
        for (chord, press) in &self.on_keys {
            let press = press.clone();
            outer = outer.on_key(chord, move |_: &mut SettingsWindow, _e: &Event, cx: &mut Cx| press(cx));
        }
        cx.default_focus(ROOT_KEY);
        outer
    }
}

fn badge_node(page_id: &str, badge: &str, look: Look) -> Node {
    let row_key = sidebar_key(page_id);
    let dark = look.dark;
    let fill = if look.key { SIDEBAR_BADGE_FILL.get(dark) } else { SIDEBAR_BADGE_INACTIVE_FILL.get(dark) };
    let text_color = if look.key { SIDEBAR_BADGE_TEXT } else { SECONDARY.get(dark) };
    row()
        .key(format!("{row_key}/badge"))
        .h(SIDEBAR_BADGE_HEIGHT)
        .min_w(SIDEBAR_BADGE_MIN_WIDTH)
        .px(SIDEBAR_BADGE_PADDING_X)
        .rounded(SIDEBAR_BADGE_RADIUS)
        .bg(fill)
        .items_center()
        .justify_center()
        .shrink(0.0)
        .child(
            text(badge)
                .key(format!("{row_key}/badge-text"))
                .size(SIDEBAR_BADGE_TEXT_SIZE)
                .weight(WEIGHT_MEDIUM)
                .color(text_color)
                .shrink(0.0)
                .ax_hidden(),
        )
}

fn user_row(user: &User, selected: bool, look: Look) -> Node {
    let dark = look.dark;
    let mut node = row()
        .h(USER_ROW_HEIGHT)
        .w_full()
        .px(USER_ROW_SIDE_PADDING)
        .py(USER_ROW_PADDING_Y)
        .gap(USER_ROW_GAP)
        .items_center()
        .rounded(SIDEBAR_ROW_RADIUS)
        .key(USER_KEY)
        .ax_selected(selected);
    let name_color = SIDEBAR_TEXT.get(dark);
    let detail_color = SIDEBAR_DETAIL.get(dark);
    if selected {
        let fill = if look.key { SELECTION.get(dark) } else { INACTIVE_SELECTION.get(dark) };
        node = node.bg(fill);
    }
    if let Some(page) = &user.page {
        let id = page.clone();
        node = node.on_click(move |w: &mut SettingsWindow, _e: &Event, cx: &mut Cx| w.open_user(&id, cx)).label(&user.name);
    }
    let picture = match &user.picture {
        Some(path) => image(path.as_str()).w(USER_PICTURE_SIZE).h(USER_PICTURE_SIZE).rounded(USER_PICTURE_RADIUS),
        None => match &user.symbol {
            Some(name) if name.ends_with(".circle.fill") => stack()
                .w(USER_WHOLE_SIZE)
                .h(USER_WHOLE_SIZE)
                .mr(USER_WHOLE_TRAILING)
                .items_center()
                .child(row().w(USER_DISC_SIZE).h(USER_DISC_SIZE).rounded(USER_DISC_RADIUS).bg(USER_DISC_FILL))
                .child(symbol(name.as_str()).size(USER_WHOLE_SYMBOL_SIZE).weight(WEIGHT_REGULAR).color(USER_WHOLE_SYMBOL)),
            symbol_name => {
                let mark = match symbol_name {
                    Some(name) => symbol(name.as_str()).size(USER_SYMBOL_SIZE).weight(WEIGHT_SEMIBOLD).color(USER_MARK),
                    None => text(initials(&user.name)).size(USER_INITIALS_SIZE).weight(WEIGHT_SEMIBOLD).color(USER_MARK),
                };
                row()
                    .w(USER_PICTURE_SIZE)
                    .h(USER_PICTURE_SIZE)
                    .rounded(USER_PICTURE_RADIUS)
                    .bg(USER_FALLBACK_BG.get(dark))
                    .items_center()
                    .justify_center()
                    .child(mark)
            }
        },
    }
    .key(USER_AVATAR_KEY);
    let mut info = col()
        .grow()
        .pt(USER_TEXT_TOP)
        .gap(USER_TEXT_GAP)
        .child(text(&user.name).key(format!("{USER_KEY}/name")).size(USER_NAME_SIZE).weight(WEIGHT_SEMIBOLD).color(name_color).truncate());
    if let Some(detail) = &user.detail {
        info = info.child(text(detail).size(USER_DETAIL_SIZE).weight(WEIGHT_REGULAR).color(detail_color).truncate());
    }
    node.child(picture).child(info)
}

fn initials(name: &str) -> String {
    let mut out = String::new();
    for word in name.split_whitespace() {
        if let Some(ch) = word.chars().next() {
            out.extend(ch.to_uppercase());
            if out.chars().count() >= 2 {
                break;
            }
        }
    }
    if out.is_empty() {
        "?".to_string()
    } else {
        out
    }
}

fn section_node(section: BuiltSection, card_key: String, look: Look) -> Node {
    let dark = look.dark;
    let mut node = col().w_full();
    if let Some(title) = &section.title {
        node = node.child(
            text(title)
                .size(SECTION_TITLE_SIZE)
                .weight(WEIGHT_SEMIBOLD)
                .color(TEXT.get(dark))
                .pl(SECTION_LEADING)
                .h(SECTION_TITLE_HEIGHT)
                .mb(SECTION_TITLE_GAP)
                .truncate(),
        );
    }
    let count = section.rows.len();
    let mut card = col().w_full().rounded(CARD_RADIUS).bg(CARD.get(dark)).key(&card_key);
    for (index, built_row) in section.rows.into_iter().enumerate() {
        card = card.child(built_row.node);
        if index + 1 < count {
            card = card.child(row().h(SEPARATOR_HEIGHT).ml(SEPARATOR_INSET).mr(SEPARATOR_INSET).bg(SEPARATOR.get(dark)));
        }
    }
    node = node.child(card);
    if let Some(footer) = &section.footer {
        node = node.child(
            text(footer)
                .size(SECTION_FOOTER_SIZE)
                .weight(WEIGHT_REGULAR)
                .color(SECONDARY.get(dark))
                .pl(SECTION_LEADING)
                .pr(ROW_SIDE_PADDING)
                .mt(SECTION_FOOTER_GAP),
        );
    }
    node
}
