//! Every measurement and colour the settings window draws with.

use coffee::{Color, rgb};

/// A light and a dark appearance value.
#[derive(Clone, Copy)]
pub(crate) struct Pair {
    light: Color,
    dark: Color,
}

impl Pair {
    /// The pair of two colours.
    pub(crate) const fn new(light: Color, dark: Color) -> Pair {
        Pair { light, dark }
    }
    /// The colour for the appearance.
    pub(crate) const fn get(self, dark: bool) -> Color {
        if dark { self.dark } else { self.light }
    }
}

/// The window's appearance and key state for one render.
#[derive(Clone, Copy)]
pub(crate) struct Look {
    /// Whether the window draws in a dark appearance.
    pub(crate) dark: bool,
    /// Whether the window is key.
    pub(crate) key: bool,
}

/// Initial window width.
pub(crate) const WINDOW_WIDTH: f32 = 740.0;
/// Initial window height.
pub(crate) const WINDOW_HEIGHT: f32 = 625.0;
/// Smallest window width.
pub(crate) const WINDOW_MIN_WIDTH: f32 = 740.0;
/// Smallest window height.
pub(crate) const WINDOW_MIN_HEIGHT: f32 = 470.0;
/// Close button's left edge.
pub(crate) const TRAFFIC_LIGHTS_X: f32 = 19.0;
/// Close button's top edge.
pub(crate) const TRAFFIC_LIGHTS_Y: f32 = 19.0;

/// Sidebar width.
pub(crate) const SIDEBAR_WIDTH: f32 = 232.0;
/// Space at the top of the sidebar for the traffic lights.
pub(crate) const TRAFFIC_LIGHTS_SPACE: f32 = 60.0;
/// Height of the search field.
pub(crate) const SEARCH_HEIGHT: f32 = 30.0;
/// Space between the search field and the list.
pub(crate) const SEARCH_BOTTOM_PADDING: f32 = 8.0;
/// How much higher the list starts when the first search entry is a result row.
pub(crate) const SEARCH_HIT_LIFT: f32 = 5.5;
/// Side padding shared by the search field and the list.
pub(crate) const SIDEBAR_SIDE_PADDING: f32 = 10.0;
/// Sidebar row height.
pub(crate) const SIDEBAR_ROW_HEIGHT: f32 = 32.0;
/// Sidebar row corner radius.
pub(crate) const SIDEBAR_ROW_RADIUS: f32 = 8.0;
/// Left padding of a sidebar row, its content starting at x 19.
pub(crate) const SIDEBAR_ROW_LEADING: f32 = 9.0;
/// Right padding of a sidebar row.
pub(crate) const SIDEBAR_ROW_TRAILING: f32 = 6.0;
/// Space between a sidebar row's icon tile and title.
pub(crate) const SIDEBAR_ROW_GAP: f32 = 7.0;
/// Space between sidebar rows in one group.
pub(crate) const SIDEBAR_LIST_GAP: f32 = 0.0;
/// Space between sidebar groups.
pub(crate) const SIDEBAR_GROUP_GAP: f32 = 13.0;
/// Bottom padding of the sidebar list.
pub(crate) const SIDEBAR_LIST_BOTTOM_PADDING: f32 = 8.0;
/// Sidebar row title size.
pub(crate) const SIDEBAR_TEXT_SIZE: f32 = 13.0;
/// Height of one sidebar text line.
pub(crate) const SIDEBAR_TEXT_HEIGHT: f32 = 16.0;
/// Line height multiple giving a 16 pt sidebar text line.
pub(crate) const SIDEBAR_TEXT_LINE_HEIGHT: f32 = SIDEBAR_TEXT_HEIGHT / SIDEBAR_TEXT_SIZE;
/// Sidebar text colour while the window is key.
pub(crate) const SIDEBAR_TEXT: Pair = Pair::new(Color::BLACK, Color::WHITE);
/// Space kept around a selected sidebar row when scrolling it into view.
pub(crate) const SIDEBAR_SCROLL_MARGIN: f32 = 4.0;
/// Font size of the no-results magnifying glass symbol, whose ink box is 34 pt.
pub(crate) const NO_RESULTS_SYMBOL_SIZE: f32 = 35.0;
/// Colour of the no-results magnifying glass symbol.
pub(crate) const NO_RESULTS_SYMBOL: Pair = Pair::new(Color::BLACK.alpha(0.28), Color::WHITE.alpha(0.26));
/// Text size of the no-results title and hint.
pub(crate) const NO_RESULTS_TEXT_SIZE: f32 = 15.0;
/// Height of one no-results text line.
pub(crate) const NO_RESULTS_TEXT_HEIGHT: f32 = 20.0;
/// Line height multiple giving a 20 pt no-results text line.
pub(crate) const NO_RESULTS_LINE_HEIGHT: f32 = NO_RESULTS_TEXT_HEIGHT / NO_RESULTS_TEXT_SIZE;
/// Colour of the no-results title.
pub(crate) const NO_RESULTS_TITLE: Pair = Pair::new(Color::BLACK.alpha(0.925), Color::WHITE.alpha(0.92));
/// Space between the no-results symbol and its title line box.
pub(crate) const NO_RESULTS_SYMBOL_GAP: f32 = 16.0;
/// Space between the no-results title and hint line boxes.
pub(crate) const NO_RESULTS_TEXT_GAP: f32 = 2.0;
/// Width limit of the no-results hint so its wrap leaves "new search." on the second line.
pub(crate) const NO_RESULTS_HINT_WIDTH: f32 = 200.0;
/// Margin on the centred no-results block: how far above the middle of the list it sits.
pub(crate) const NO_RESULTS_OFFSET: f32 = -1.5;
/// Sidebar selection fill while the window is key.
pub(crate) const SELECTION: Pair = Pair::new(Color::BLACK.alpha(0.10), Color::WHITE.alpha(0.14));
/// Sidebar selection fill when the window is not key.
pub(crate) const INACTIVE_SELECTION: Pair = Pair::new(Color::BLACK.alpha(0.045), Color::WHITE.alpha(0.07));
/// The widest a search result's text gets before it wraps.
pub(crate) const RESULT_TEXT_WIDTH: f32 = 152.0;
/// Top and bottom padding of a search result row.
pub(crate) const RESULT_PADDING_Y: f32 = 5.5;
/// Space between a result's row title and page title.
pub(crate) const RESULT_LINE_GAP: f32 = 1.0;
/// Height of a result's page title line.
pub(crate) const RESULT_PAGE_TITLE_HEIGHT: f32 = 17.0;
/// Line height multiple giving a 17 pt page title line in a result.
pub(crate) const RESULT_PAGE_TITLE_LINE_HEIGHT: f32 = RESULT_PAGE_TITLE_HEIGHT / SIDEBAR_TEXT_SIZE;
/// Height of a one-line search result row, used for reveal geometry.
pub(crate) const RESULT_ROW_HEIGHT: f32 = RESULT_PADDING_Y * 2.0 + SIDEBAR_TEXT_HEIGHT + RESULT_LINE_GAP + RESULT_PAGE_TITLE_HEIGHT;
/// How far a result's icon tile is raised to centre it on the row title's first line.
pub(crate) const RESULT_ICON_RAISE: f32 = 2.0;
/// User row height.
pub(crate) const USER_ROW_HEIGHT: f32 = 46.0;
/// Vertical inset of the user row content.
pub(crate) const USER_ROW_PADDING_Y: f32 = 4.0;
/// Side padding of the user row, its content starting at x 16.
pub(crate) const USER_ROW_SIDE_PADDING: f32 = 6.0;
/// User picture diameter.
pub(crate) const USER_PICTURE_SIZE: f32 = 38.0;
/// User picture corner radius.
pub(crate) const USER_PICTURE_RADIUS: f32 = 19.0;
/// Size of the box holding a whole-picture (`person.crop.circle.fill`) user symbol.
pub(crate) const USER_WHOLE_SIZE: f32 = 36.0;
/// Trailing margin after a whole-picture symbol so its slot matches the user picture width.
pub(crate) const USER_WHOLE_TRAILING: f32 = USER_PICTURE_SIZE - USER_WHOLE_SIZE;
/// Diameter of the white disc inside a whole-picture symbol.
pub(crate) const USER_DISC_SIZE: f32 = 28.0;
/// Corner radius of the white disc inside a whole-picture symbol.
pub(crate) const USER_DISC_RADIUS: f32 = 14.0;
/// Fill of the white disc inside a whole-picture symbol.
pub(crate) const USER_DISC_FILL: Color = Color::WHITE;
/// Size of a whole-picture symbol drawn over its disc.
pub(crate) const USER_WHOLE_SYMBOL_SIZE: f32 = 27.0;
/// Colour of a whole-picture symbol in both appearances.
pub(crate) const USER_WHOLE_SYMBOL: Color = rgb(0xa5a5a5);
/// Space between the user picture and name.
pub(crate) const USER_ROW_GAP: f32 = 8.0;
/// Space between the user's name and detail line.
pub(crate) const USER_TEXT_GAP: f32 = 2.0;
/// Top padding on the user's text column; being centred, it moves the lines 0.5 pt down.
pub(crate) const USER_TEXT_TOP: f32 = 1.0;
/// Colour of a second line in the sidebar.
pub(crate) const SIDEBAR_DETAIL: Pair = Pair::new(Color::BLACK.alpha(0.435), Color::WHITE.alpha(0.355));
/// User name size.
pub(crate) const USER_NAME_SIZE: f32 = 13.0;
/// User detail size.
pub(crate) const USER_DETAIL_SIZE: f32 = 11.0;
/// Initials size in the fallback user picture.
pub(crate) const USER_INITIALS_SIZE: f32 = 13.0;
/// Symbol size in a fallback user picture that uses a symbol.
pub(crate) const USER_SYMBOL_SIZE: f32 = 18.0;
/// White marks in the user picture.
pub(crate) const USER_MARK: Color = Color::WHITE;
/// Fallback user picture background.
pub(crate) const USER_FALLBACK_BG: Pair = Pair::new(rgb(0x8e8e93), rgb(0x636366));
/// Fill of a sidebar badge while the window is key.
pub(crate) const SIDEBAR_BADGE_FILL: Pair = Pair::new(rgb(0xf02d32), rgb(0xff4245));
/// Fill of a sidebar badge when the window is not key.
pub(crate) const SIDEBAR_BADGE_INACTIVE_FILL: Pair = Pair::new(Color::BLACK.alpha(0.06), Color::WHITE.alpha(0.10));
/// Text colour of a sidebar badge while the window is key.
pub(crate) const SIDEBAR_BADGE_TEXT: Color = Color::WHITE;
/// Sidebar badge text size.
pub(crate) const SIDEBAR_BADGE_TEXT_SIZE: f32 = 11.0;
/// Height of a sidebar badge.
pub(crate) const SIDEBAR_BADGE_HEIGHT: f32 = 17.0;
/// Minimum width of a sidebar badge.
pub(crate) const SIDEBAR_BADGE_MIN_WIDTH: f32 = 18.0;
/// Side padding of a sidebar badge.
pub(crate) const SIDEBAR_BADGE_PADDING_X: f32 = 5.0;
/// Corner radius of a sidebar badge capsule.
pub(crate) const SIDEBAR_BADGE_RADIUS: f32 = SIDEBAR_BADGE_HEIGHT / 2.0;

/// Sidebar icon tile size.
pub(crate) const ICON_TILE_SIZE: f32 = 20.0;
/// Sidebar icon tile corner radius.
pub(crate) const ICON_TILE_RADIUS: f32 = 5.5;
/// Symbol size inside a sidebar icon tile.
pub(crate) const ICON_GLYPH_SIZE: f32 = 11.0;
/// Card row icon tile size.
pub(crate) const CARD_ICON_TILE_SIZE: f32 = 23.0;
/// Card row icon tile corner radius.
pub(crate) const CARD_ICON_TILE_RADIUS: f32 = 6.3;
/// Symbol size inside a card row icon tile.
pub(crate) const CARD_ICON_GLYPH_SIZE: f32 = 13.0;
/// Left edge of a card row's icon tile from the card edge.
pub(crate) const CARD_ICON_LEFT: f32 = 12.5;
/// Space between a card row's icon tile and title.
pub(crate) const CARD_ICON_GAP: f32 = 12.5;
/// Icon tile gradient angle, top to bottom.
pub(crate) const TILE_GRADIENT_ANGLE: f32 = 180.0;
/// Gradient stop position at the top of an icon tile.
pub(crate) const TILE_GRADIENT_TOP: f32 = 0.0;
/// Gradient stop position at the bottom of an icon tile.
pub(crate) const TILE_GRADIENT_BOTTOM: f32 = 1.0;
/// Top highlight of an icon tile's gradient.
pub(crate) const TILE_HIGHLIGHT: Color = Color::WHITE.alpha(0.09);
/// Bottom end of an icon tile's gradient, the plain tint.
pub(crate) const TILE_GRADIENT_END: Color = Color::WHITE.alpha(0.0);
/// Symbol colour inside an icon tile.
pub(crate) const TILE_GLYPH: Color = Color::WHITE;

/// Height of the detail's top bar.
pub(crate) const DETAIL_BAR_HEIGHT: f32 = 52.0;
/// Detail page title size.
pub(crate) const DETAIL_TITLE_SIZE: f32 = 15.0;
/// Detail page title colour while the window is key.
pub(crate) const DETAIL_TITLE: Pair = Pair::new(Color::BLACK.alpha(0.75), Color::WHITE.alpha(0.97));
/// Detail page title colour when the window is not key.
pub(crate) const DETAIL_TITLE_INACTIVE: Pair = Pair::new(Color::BLACK.alpha(0.275), Color::WHITE.alpha(0.27));
/// Leading padding of the detail top bar before the capsule.
pub(crate) const DETAIL_BAR_LEADING: f32 = 8.0;
/// Space between the back/forward capsule and the title.
pub(crate) const DETAIL_BAR_GAP: f32 = 12.0;
/// Width of the back/forward capsule.
pub(crate) const BACK_CAPSULE_WIDTH: f32 = 73.0;
/// Height of the back/forward capsule.
pub(crate) const BACK_CAPSULE_HEIGHT: f32 = 36.0;
/// Corner radius of the back/forward capsule.
pub(crate) const BACK_CAPSULE_RADIUS: f32 = 18.0;
/// Width of the back button.
pub(crate) const BACK_BUTTON_WIDTH: f32 = 36.0;
/// Width of the forward button.
pub(crate) const FORWARD_BUTTON_WIDTH: f32 = 37.0;
/// Leading inset of a capsule button that puts the chevrons at capsule x 18.5 and 55.
pub(crate) const CAPSULE_GLYPH_INSET: f32 = 1.0;
/// Chevron size in the back/forward capsule.
pub(crate) const BACK_GLYPH_SIZE: f32 = 17.0;
/// Opacity of a dimmed back or forward button in a light appearance.
pub(crate) const BACK_DISABLED_OPACITY_LIGHT: f32 = 0.28;
/// Opacity of a dimmed back or forward button in a dark appearance.
pub(crate) const BACK_DISABLED_OPACITY_DARK: f32 = 0.21;
/// Colour of the back and forward chevrons.
pub(crate) const CAPSULE_GLYPH: Pair = Pair::new(Color::BLACK, Color::WHITE);
/// Horizontal position of the capsule divider inside the capsule.
pub(crate) const CAPSULE_DIVIDER_X: f32 = 36.0;
/// Width of the capsule divider.
pub(crate) const CAPSULE_DIVIDER_WIDTH: f32 = 1.0;
/// Height of the capsule divider.
pub(crate) const CAPSULE_DIVIDER_HEIGHT: f32 = 20.0;
/// Top of the capsule divider, centred in the capsule height.
pub(crate) const CAPSULE_DIVIDER_TOP: f32 = (BACK_CAPSULE_HEIGHT - CAPSULE_DIVIDER_HEIGHT) / 2.0;
/// Colour of the capsule divider.
pub(crate) const CAPSULE_DIVIDER: Pair = Pair::new(Color::BLACK.alpha(0.17), Color::WHITE.alpha(0.22));
/// Diameter of the hover circle behind an enabled back or forward chevron.
pub(crate) const HOVER_CIRCLE_SIZE: f32 = 28.0;
/// Corner radius of the hover circle.
pub(crate) const HOVER_CIRCLE_RADIUS: f32 = HOVER_CIRCLE_SIZE / 2.0;
/// Fill of the hover circle behind an enabled back or forward chevron.
pub(crate) const HOVER_CIRCLE: Pair = Pair::new(Color::BLACK.alpha(0.05), Color::WHITE.alpha(0.10));
/// Height of the line along the bottom of the detail top bar.
pub(crate) const BAR_LINE_HEIGHT: f32 = 1.0;
/// Colour of the line just below the detail top bar in a light appearance.
pub(crate) const BAR_LINE: Color = Color::BLACK.alpha(0.055);
/// Fill of the detail top bar when the window is not key in a dark appearance.
pub(crate) const BAR_INACTIVE_FILL: Color = Color::WHITE.alpha(0.032);
/// Fill of the detail top bar when scrolled in a dark appearance.
pub(crate) const BAR_SCROLL_FILL: Color = Color::WHITE.alpha(0.05);
/// Scroll offset past which the detail counts as scrolled.
pub(crate) const BAR_SCROLL_THRESHOLD: f32 = 0.5;
/// Page content side padding.
pub(crate) const CONTENT_PADDING: f32 = 20.0;
/// Page content padding above the first section.
pub(crate) const CONTENT_TOP_PADDING: f32 = 12.0;
/// Page content padding below the last section.
pub(crate) const CONTENT_BOTTOM_PADDING: f32 = 20.0;
/// Space between two cards, when the next section has no title.
pub(crate) const SECTION_GAP: f32 = 10.0;
/// Distance from the previous card to the heading of a titled section.
pub(crate) const SECTION_TITLED_GAP: f32 = 30.0;
/// Section title size.
pub(crate) const SECTION_TITLE_SIZE: f32 = 13.0;
/// Leading alignment of section titles and footers.
pub(crate) const SECTION_LEADING: f32 = 10.0;
/// Space between a section title and its card.
pub(crate) const SECTION_TITLE_GAP: f32 = 10.0;
/// Height of a section title.
pub(crate) const SECTION_TITLE_HEIGHT: f32 = 16.0;
/// Space between a card and its footer.
pub(crate) const SECTION_FOOTER_GAP: f32 = 10.0;
/// Section footer text size.
pub(crate) const SECTION_FOOTER_SIZE: f32 = 11.0;

/// Card corner radius.
pub(crate) const CARD_RADIUS: f32 = 11.5;
/// Card background.
pub(crate) const CARD: Pair = Pair::new(Color::BLACK.alpha(0.031), Color::WHITE.alpha(0.031));
/// Primary text colour.
pub(crate) const TEXT: Pair = Pair::new(Color::BLACK.alpha(0.847), Color::WHITE.alpha(0.847));
/// Secondary text colour.
pub(crate) const SECONDARY: Pair = Pair::new(Color::BLACK.alpha(0.498), Color::WHITE.alpha(0.549));
/// Text colour in a disabled row.
pub(crate) const DISABLED_TEXT: Pair = Pair::new(Color::BLACK.alpha(0.247), Color::WHITE.alpha(0.247));
/// Row separator colour.
pub(crate) const SEPARATOR: Pair = Pair::new(Color::BLACK.alpha(0.047), Color::WHITE.alpha(0.047));
/// Row height with a value, field, slider or custom control.
pub(crate) const ROW_MIN_HEIGHT: f32 = 36.0;
/// Row height with a toggle and no subtitle.
pub(crate) const ROW_TOGGLE_HEIGHT: f32 = 36.5;
/// Row height with a pop-up and no subtitle.
pub(crate) const ROW_POPUP_HEIGHT: f32 = 37.5;
/// Row height with a push button.
pub(crate) const ROW_BUTTON_HEIGHT: f32 = 40.0;
/// Row height with a link.
pub(crate) const ROW_LINK_HEIGHT: f32 = 48.0;
/// Row side padding.
pub(crate) const ROW_SIDE_PADDING: f32 = 10.0;
/// Vertical padding of a custom row without a subtitle.
pub(crate) const CUSTOM_ROW_PADDING_Y: f32 = 6.0;
/// Row top padding with a subtitle.
pub(crate) const ROW_PADDING_TOP: f32 = 10.0;
/// Row bottom padding with a subtitle.
pub(crate) const ROW_PADDING_BOTTOM: f32 = 10.0;
/// Top padding of a button row without a subtitle.
pub(crate) const ROW_BUTTON_PADDING_TOP: f32 = 6.0;
/// Bottom padding of a button row without a subtitle.
pub(crate) const ROW_BUTTON_PADDING_BOTTOM: f32 = 10.0;
/// Push button height.
pub(crate) const BUTTON_HEIGHT: f32 = 24.0;
/// Space between items in a row.
pub(crate) const ROW_GAP: f32 = 8.0;
/// Space between a row title and its subtitle.
pub(crate) const ROW_TITLE_GAP: f32 = 2.0;
/// Row title size.
pub(crate) const ROW_TITLE_SIZE: f32 = 13.0;
/// Height of a row's title line.
pub(crate) const ROW_TITLE_HEIGHT: f32 = 16.0;
/// Line height multiple giving a 16 pt title line.
pub(crate) const ROW_TITLE_LINE_HEIGHT: f32 = ROW_TITLE_HEIGHT / ROW_TITLE_SIZE;
/// Row subtitle size.
pub(crate) const ROW_SUBTITLE_SIZE: f32 = 11.0;
/// Height of one subtitle line.
pub(crate) const ROW_SUBTITLE_HEIGHT: f32 = 14.0;
/// Line height multiple giving a 14 pt subtitle line.
pub(crate) const ROW_SUBTITLE_LINE_HEIGHT: f32 = ROW_SUBTITLE_HEIGHT / ROW_SUBTITLE_SIZE;
/// Row detail size.
pub(crate) const ROW_DETAIL_SIZE: f32 = 13.0;
/// Row value size.
pub(crate) const ROW_VALUE_SIZE: f32 = 13.0;
/// Row separator thickness.
pub(crate) const SEPARATOR_HEIGHT: f32 = 1.0;
/// Inset of a row separator at each end.
pub(crate) const SEPARATOR_INSET: f32 = 10.0;
/// Chevron size at the trailing edge of a link row.
pub(crate) const ROW_CHEVRON_SIZE: f32 = 11.0;
/// Switch width.
pub(crate) const SWITCH_WIDTH: f32 = 36.0;
/// Switch height.
pub(crate) const SWITCH_HEIGHT: f32 = 16.0;
/// Pop-up height in a row.
pub(crate) const POPUP_HEIGHT: f32 = 24.0;
/// Width of the round button drawn behind a pop-up.
pub(crate) const POPUP_BADGE_WIDTH: f32 = 20.0;
/// Height of the round button drawn behind a pop-up.
pub(crate) const POPUP_BADGE_HEIGHT: f32 = 18.0;
/// Corner radius of the pop-up badge.
pub(crate) const POPUP_BADGE_RADIUS: f32 = 9.0;
/// Inset of the pop-up badge from the pop-up's right edge.
pub(crate) const POPUP_BADGE_RIGHT: f32 = 3.5;
/// Top of the pop-up badge, centred in the pop-up height.
pub(crate) const POPUP_BADGE_TOP: f32 = (POPUP_HEIGHT - POPUP_BADGE_HEIGHT) / 2.0;
/// Fill of the pop-up badge.
pub(crate) const POPUP_BADGE_BG: Pair = Pair::new(Color::BLACK.alpha(0.077), Color::WHITE.alpha(0.077));
/// Point size of the chevrons in the pop-up badge.
pub(crate) const POPUP_BADGE_GLYPH_SIZE: f32 = 10.0;
/// Text field height in a row.
pub(crate) const ROW_FIELD_HEIGHT: f32 = 16.0;
/// How far a field extends past the row's content edge.
pub(crate) const FIELD_RIGHT_OVERHANG: f32 = 2.0;
/// Slider width in a row.
pub(crate) const SLIDER_WIDTH: f32 = 140.0;
/// Opacity of a disabled row.
pub(crate) const DISABLED_OPACITY: f32 = 0.45;

/// Regular text weight.
pub(crate) const WEIGHT_REGULAR: u16 = 400;
/// Medium text weight.
pub(crate) const WEIGHT_MEDIUM: u16 = 500;
/// Semibold text and symbol weight.
pub(crate) const WEIGHT_SEMIBOLD: u16 = 600;
/// Bold text weight.
pub(crate) const WEIGHT_BOLD: u16 = 700;
