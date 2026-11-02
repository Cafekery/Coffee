//! A modular settings window for Coffee apps that looks and behaves like macOS System Settings.
//!
//! An app declares its pages, sections and rows; Coffee draws the window, sidebar, grouped cards,
//! navigation, search and native controls.
//!
//! # Example
//!
//! ```no_run
//! use coffee::*;
//! use coffee_settings::{Page, Row, Section, Settings, User, tint};
//!
//! #[derive(Default)]
//! struct State { name: String, dark: bool }
//!
//! fn main() {
//!     coffee::run(|cx| {
//!         let state = cx.new(State::default());
//!         Settings::new("Settings")
//!             .user(&state, |s, cx| {
//!                 let s = s.read(cx);
//!                 User::new(&s.name).detail("Local account").page("account")
//!             })
//!             .page(Page::new("general", "General", "gearshape.fill", tint::GRAY, &state, |s, cx| {
//!                 let s = s.read(cx);
//!                 vec![
//!                     Section::new().title("Appearance").row(Row::toggle("Dark Mode", s.dark, |s: &mut State, on, _| s.dark = on)),
//!                     Section::new().title("Account").footer("The name shown in this app.").row(Row::link("Name", "account")),
//!                 ]
//!             }))
//!             .subpage(Page::new("account", "Account", "person.fill", tint::BLUE, &state, |s, cx| {
//!                 let s = s.read(cx);
//!                 vec![Section::new().row(Row::field("Name", &s.name, |s: &mut State, text, _| s.name = text.to_string()))]
//!             }))
//!             .show(cx);
//!     });
//! }
//! ```
#![cfg(target_os = "macos")]

use coffee::{Color, Cx, Entity, Material, Node, Window, WindowId};
use metrics::{Look, TRAFFIC_LIGHTS_X, TRAFFIC_LIGHTS_Y, WINDOW_HEIGHT, WINDOW_MIN_HEIGHT, WINDOW_MIN_WIDTH, WINDOW_WIDTH};
use std::cell::RefCell;
use std::rc::Rc;
use window::SettingsWindow;

mod metrics;
mod rows;
mod window;

pub use rows::{Row, Section};

use rows::BuiltSection;

/// The erased user-row closure.
pub(crate) type UserFn = Box<dyn Fn(&mut Cx) -> User>;
/// The erased page renderer.
pub(crate) type PageRender = Box<dyn Fn(&mut Cx, Look) -> Vec<BuiltSection>>;
/// The erased page-change callback.
pub(crate) type PageChangeFn = Rc<dyn Fn(&str, &mut Cx)>;
/// The erased sidebar-badge closure.
pub(crate) type PageBadgeFn = Box<dyn Fn(&mut Cx) -> Option<String>>;
/// The erased page-visibility closure.
pub(crate) type PageVisibleFn = Box<dyn Fn(&mut Cx) -> bool>;
/// The erased app key handler.
pub(crate) type OnKeyFn = Rc<dyn Fn(&mut Cx)>;
/// How a page's detail is drawn.
pub(crate) enum PageBody {
    /// Sections built from rows.
    Sections(PageRender),
    /// The app's own node across the detail.
    Custom(Box<dyn Fn(&mut Cx) -> Node>),
}

/// The system tint colours for page and row icons.
pub mod tint {
    use coffee::rgb;
    /// System gray.
    pub const GRAY: coffee::Color = rgb(0x8e8e93);
    /// System blue.
    pub const BLUE: coffee::Color = rgb(0x0088ff);
    /// System green.
    pub const GREEN: coffee::Color = rgb(0x34c759);
    /// System orange.
    pub const ORANGE: coffee::Color = rgb(0xff8d28);
    /// System red.
    pub const RED: coffee::Color = rgb(0xff383c);
    /// System purple.
    pub const PURPLE: coffee::Color = rgb(0xcb30e0);
    /// System pink.
    pub const PINK: coffee::Color = rgb(0xff2d55);
    /// System teal.
    pub const TEAL: coffee::Color = rgb(0x00c3d0);
    /// System indigo.
    pub const INDIGO: coffee::Color = rgb(0x6155f5);
    /// System yellow.
    pub const YELLOW: coffee::Color = rgb(0xffcc00);
    /// System black.
    pub const BLACK: coffee::Color = rgb(0x000000);
}

/// A settings window: its pages, in sidebar order.
pub struct Settings {
    pub(crate) title: String,
    pub(crate) user: Option<UserFn>,
    pub(crate) pages: Vec<Page>,
    pub(crate) subpages: Vec<Page>,
    pub(crate) gaps: Vec<bool>,
    pub(crate) pending_gap: bool,
    pub(crate) on_page: Option<PageChangeFn>,
    pub(crate) on_keys: Vec<(String, OnKeyFn)>,
    pub(crate) activate: Option<bool>,
}

impl Settings {
    /// A settings window titled for the Window menu and identified by that title.
    pub fn new(title: &str) -> Settings {
        Settings { title: title.to_string(), user: None, pages: Vec::new(), subpages: Vec::new(), gaps: Vec::new(), pending_gap: false, on_page: None, on_keys: Vec::new(), activate: None }
    }
    /// Sets the person at the top of the sidebar.
    pub fn user<S: 'static>(mut self, state: &Entity<S>, user: impl Fn(&Entity<S>, &mut Cx) -> User + 'static) -> Settings {
        let state = *state;
        self.user = Some(Box::new(move |cx| user(&state, cx)));
        self
    }
    /// Adds a sidebar page.
    pub fn page(mut self, page: Page) -> Settings {
        let gap = std::mem::replace(&mut self.pending_gap, false);
        self.gaps.push(gap);
        self.pages.push(page);
        self
    }
    /// Makes the next page start a new sidebar group.
    pub fn gap(mut self) -> Settings {
        self.pending_gap = true;
        self
    }
    /// Adds a page not in the sidebar, reached by a link row or the user row.
    pub fn subpage(mut self, page: Page) -> Settings {
        self.subpages.push(page);
        self
    }
    /// Runs `change` with the page id each time the window moves to another page, but not when it opens.
    pub fn on_page<S: 'static>(mut self, state: &Entity<S>, change: impl Fn(&mut S, &str, &mut Cx) + 'static) -> Settings {
        let state = *state;
        self.on_page = Some(Rc::new(move |page: &str, cx: &mut Cx| {
            if state.is_alive(cx) {
                state.update(cx, |s, cx| change(s, page, cx));
            }
        }));
        self
    }
    /// Runs `press` on `chord` anywhere in the window except while a native text field, such as the search field, has focus; the window's own keys win.
    pub fn on_key<S: 'static>(mut self, chord: &str, state: &Entity<S>, press: impl Fn(&mut S, &mut Cx) + 'static) -> Settings {
        let state = *state;
        self.on_keys.push((
            chord.to_string(),
            Rc::new(move |cx: &mut Cx| {
                if state.is_alive(cx) {
                    state.update(cx, |s, cx| press(s, cx));
                }
            }),
        ));
        self
    }
    /// Sets whether the window takes focus when it opens; unsaid leaves the window's default.
    pub fn activate(mut self, activate: bool) -> Settings {
        self.activate = Some(activate);
        self
    }
    /// Opens the window, or brings the open one with this title forward.
    pub fn show(self, cx: &mut Cx) -> WindowId {
        self.show_on(None, cx)
    }
    /// Opens the window on the given page, or brings it forward there.
    pub fn show_page(self, id: &str, cx: &mut Cx) -> WindowId {
        assert!(self.pages.iter().chain(self.subpages.iter()).any(|page| page.id == id), "settings: show_page names unknown page {id:?}");
        self.show_on(Some(id), cx)
    }
    fn show_on(self, start: Option<&str>, cx: &mut Cx) -> WindowId {
        {
            let mut seen: Vec<&str> = Vec::new();
            for page in self.pages.iter().chain(self.subpages.iter()) {
                if seen.contains(&page.id.as_str()) {
                    panic!("settings: duplicate page id {:?}", page.id);
                }
                seen.push(&page.id);
            }
        }
        let title = self.title.clone();
        let activate = self.activate;
        if let Some((id, entity)) = open_entry(&title, cx) {
            if activate != Some(false) {
                cx.activate_window(id);
            }
            if let Some(page) = start {
                let page = page.to_string();
                if entity.is_alive(cx) {
                    entity.update(cx, |w, cx| w.open(&page, cx));
                }
            }
            return id;
        }
        let entity = cx.new(SettingsWindow::new(self, start));
        let mut window = Window::new(&title)
            .size(WINDOW_WIDTH, WINDOW_HEIGHT)
            .min_size(WINDOW_MIN_WIDTH, WINDOW_MIN_HEIGHT)
            .will_resize(|proposed| coffee::size(WINDOW_WIDTH, proposed.h))
            .transparent_titlebar()
            .vibrancy(Material::WindowBackground)
            .traffic_lights(TRAFFIC_LIGHTS_X, TRAFFIC_LIGHTS_Y);
        if let Some(activate) = activate {
            window = window.activate(activate);
        }
        let id = cx.window(window, entity);
        OPEN.with(|open| open.borrow_mut().push(OpenWindow { title, id, entity }));
        cx.on_window_closed(id, &entity, move |_, _| {
            OPEN.with(|open| open.borrow_mut().retain(|entry| entry.id != id));
        });
        id
    }
}

/// The person using the app.
pub struct User {
    pub(crate) name: String,
    pub(crate) detail: Option<String>,
    pub(crate) picture: Option<String>,
    pub(crate) symbol: Option<String>,
    pub(crate) page: Option<String>,
}

impl User {
    /// A user with the given name.
    pub fn new(name: &str) -> User {
        User { name: name.to_string(), detail: None, picture: None, symbol: None, page: None }
    }
    /// Sets the second line under the name.
    pub fn detail(mut self, detail: &str) -> User {
        self.detail = Some(detail.to_string());
        self
    }
    /// Sets an image file for the picture; without one the circle shows the initials.
    pub fn picture(mut self, path: &str) -> User {
        self.picture = Some(path.to_string());
        self
    }
    /// Uses an SF Symbol instead of the initials; one whose name ends in ".circle.fill" is drawn as the whole picture.
    pub fn symbol(mut self, symbol: &str) -> User {
        self.symbol = Some(symbol.to_string());
        self
    }
    /// Makes a click on the row open the page with that id.
    pub fn page(mut self, id: &str) -> User {
        self.page = Some(id.to_string());
        self
    }
}

/// One settings page.
pub struct Page {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) symbol: String,
    pub(crate) tint: Color,
    pub(crate) render: PageBody,
    pub(crate) badge: Option<PageBadgeFn>,
    pub(crate) visible: Option<PageVisibleFn>,
}

impl Page {
    /// A page with an id, title, sidebar symbol and tint, bound to state and its content.
    pub fn new<S: 'static>(
        id: &str,
        title: &str,
        symbol: &str,
        tint: Color,
        state: &Entity<S>,
        content: impl Fn(&Entity<S>, &mut Cx) -> Vec<Section<S>> + 'static,
    ) -> Page {
        let state = *state;
        let page_id = id.to_string();
        let render_id = page_id.clone();
        Page {
            id: page_id,
            title: title.to_string(),
            symbol: symbol.to_string(),
            tint,
            render: PageBody::Sections(Box::new(move |cx: &mut Cx, look: Look| {
                let sections = content(&state, cx);
                rows::build_sections(&render_id, state, sections, look)
            })),
            badge: None,
            visible: None,
        }
    }
    /// A page the app's own node fills below the detail bar; a screen with a `list` is its own view, returned with `coffee::view(&entity)`.
    pub fn custom<S: 'static>(id: &str, title: &str, symbol: &str, tint: Color, state: &Entity<S>, content: impl Fn(&Entity<S>, &mut Cx) -> Node + 'static) -> Page {
        let state = *state;
        Page {
            id: id.to_string(),
            title: title.to_string(),
            symbol: symbol.to_string(),
            tint,
            render: PageBody::Custom(Box::new(move |cx: &mut Cx| content(&state, cx))),
            badge: None,
            visible: None,
        }
    }
    /// Sets the trailing sidebar badge text; None or empty draws nothing, and the closure runs for listed rows only.
    pub fn badge<S: 'static>(mut self, state: &Entity<S>, badge: impl Fn(&Entity<S>, &mut Cx) -> Option<String> + 'static) -> Page {
        let state = *state;
        self.badge = Some(Box::new(move |cx: &mut Cx| badge(&state, cx)));
        self
    }
    /// Sets whether the page is shown; the closure runs once at the start of each render.
    pub fn visible<S: 'static>(mut self, state: &Entity<S>, visible: impl Fn(&Entity<S>, &mut Cx) -> bool + 'static) -> Page {
        let state = *state;
        self.visible = Some(Box::new(move |cx: &mut Cx| visible(&state, cx)));
        self
    }
}

struct OpenWindow {
    title: String,
    id: WindowId,
    entity: Entity<SettingsWindow>,
}

thread_local! {
    static OPEN: RefCell<Vec<OpenWindow>> = const { RefCell::new(Vec::new()) };
}

fn open_entry(title: &str, cx: &Cx) -> Option<(WindowId, Entity<SettingsWindow>)> {
    let live = cx.windows();
    OPEN.with(|open| {
        let mut open = open.borrow_mut();
        open.retain(|entry| live.contains(&entry.id));
        open.iter().find(|entry| entry.title == title).map(|entry| (entry.id, entry.entity))
    })
}
