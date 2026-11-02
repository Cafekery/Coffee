//! A notes app's settings window, built with `coffee_settings` to show the crate's whole surface.

use coffee::{Color, Cx, Entity, Node, View, col, list, row, text};
use coffee_settings::{Page, Row, Section, Settings, User, tint};

/// Every preference the demo window shows, kept in memory for the life of the app.
struct Prefs {
    open_at_login: bool,
    show_in_dock: bool,
    show_in_menu_bar: bool,
    play_sounds: bool,
    volume: f32,
    update_automatically: bool,
    update_checked: bool,
    new_note: usize,
    quick_search: usize,
    start_with_clipboard: bool,
    font: usize,
    font_size: usize,
    check_spelling: bool,
    smart_quotes: bool,
    folder: String,
    keep_versions: bool,
    delete_after: usize,
    recents_cleared: bool,
    signed_in: bool,
    device_name: String,
    shows_debug: bool,
    verbose_log: bool,
}

impl Default for Prefs {
    fn default() -> Prefs {
        Prefs {
            open_at_login: true,
            show_in_dock: true,
            show_in_menu_bar: true,
            play_sounds: true,
            volume: 0.6,
            update_automatically: true,
            update_checked: false,
            new_note: 0,
            quick_search: 1,
            start_with_clipboard: true,
            font: 1,
            font_size: 1,
            check_spelling: true,
            smart_quotes: false,
            folder: String::from("Notes"),
            keep_versions: true,
            delete_after: 2,
            recents_cleared: false,
            signed_in: true,
            device_name: String::from("Jane’s MacBook Pro"),
            shows_debug: false,
            verbose_log: false,
        }
    }
}

/// Note titles the Recent list cycles through; its 200 rows cycle these and TIMES.
const NOTES: [&str; 10] = [
    "Groceries for the weekend",
    "Ideas for the garden",
    "Books to read this winter",
    "Packing list for Lisbon",
    "Questions for the landlord",
    "Sourdough, second attempt",
    "Notes from Thursday’s meeting",
    "Birthday presents",
    "Paint colours for the hallway",
    "Walks to try near the coast",
];

/// Times shown beside the Recent rows, newest first; the 200 rows cycle these and NOTES.
const TIMES: [&str; 30] = [
    "9:41", "9:12", "8:47", "8:23", "8:05", "7:39", "7:11", "6:54", "6:20", "5:47", "4:50", "3:56",
    "3:12", "2:34", "1:45", "1:08", "12:20", "12:02", "11:29", "11:02", "10:40", "10:15", "9:41",
    "9:05", "8:30", "7:38", "6:47", "5:27", "4:31", "3:21",
];

/// Builds the whole settings window: the user row, six pages, two gaps and the About subpage.
fn settings(prefs: &Entity<Prefs>, recent: &Entity<Recent>) -> Settings {
    Settings::new("Settings")
        .user(prefs, |prefs: &Entity<Prefs>, cx: &mut Cx| {
            if prefs.read(cx).signed_in {
                User::new("Jane").detail("jane@example.com").page("account")
            } else {
                User::new("Not Signed In").detail("Notes stay on this Mac").symbol("person.crop.circle.fill").page("account")
            }
        })
        .page(Page::new("general", "General", "gearshape.fill", tint::GRAY, prefs, page_general))
        .page(Page::new("shortcuts", "Shortcuts", "command", tint::BLUE, prefs, page_shortcuts))
        .gap()
        .page(Page::new("editor", "Editor", "textformat", tint::PURPLE, prefs, page_editor))
        .page(Page::custom("recent", "Recent", "clock.fill", tint::INDIGO, recent, |recent: &Entity<Recent>, _: &mut Cx| {
            coffee::view(recent)
        }))
        .gap()
        .page(
            Page::new("account", "Account", "person.fill", tint::TEAL, prefs, page_account).badge(
                prefs,
                |prefs: &Entity<Prefs>, cx: &mut Cx| (!prefs.read(cx).signed_in).then(|| String::from("Not syncing")),
            ),
        )
        .page(
            Page::new("debug", "Debug", "ladybug.fill", tint::GRAY, prefs, page_debug)
                .visible(prefs, |prefs: &Entity<Prefs>, cx: &mut Cx| prefs.read(cx).shows_debug),
        )
        .subpage(Page::new("about", "About", "info.circle.fill", tint::GRAY, prefs, page_about))
        .on_key("shift-cmd-d", prefs, |p: &mut Prefs, _cx: &mut Cx| p.shows_debug = !p.shows_debug)
}

/// General: startup, sounds, updates, old versions and the link to About.
fn page_general(prefs: &Entity<Prefs>, cx: &mut Cx) -> Vec<Section<Prefs>> {
    let p = prefs.read(cx);
    vec![
        Section::new()
            .row(Row::toggle("Open at login", p.open_at_login, |p: &mut Prefs, on: bool, _cx: &mut Cx| p.open_at_login = on))
            .row(Row::toggle("Show in Dock", p.show_in_dock, |p: &mut Prefs, on: bool, _cx: &mut Cx| p.show_in_dock = on))
            .row(Row::toggle("Show in menu bar", p.show_in_menu_bar, |p: &mut Prefs, on: bool, _cx: &mut Cx| p.show_in_menu_bar = on)),
        Section::new()
            .title("Sound")
            .row(Row::toggle("Play sounds", p.play_sounds, |p: &mut Prefs, on: bool, _cx: &mut Cx| p.play_sounds = on))
            .row(
                Row::slider("Volume", p.volume, 0.0..=1.0, |p: &mut Prefs, v: f32, _cx: &mut Cx| p.volume = v)
                    .enabled(p.play_sounds),
            ),
        Section::new()
            .title("Updates")
            .row(Row::toggle("Update automatically", p.update_automatically, |p: &mut Prefs, on: bool, _cx: &mut Cx| {
                p.update_automatically = on
            }))
            .row(
                Row::button("Check for updates", "Check Now", |p: &mut Prefs, _cx: &mut Cx| p.update_checked = true)
                    .subtitle(if p.update_checked { "You’re up to date" } else { "Version 1.0" }),
            ),
        Section::new()
            .title("Versions")
            .row(Row::toggle("Keep old versions", p.keep_versions, |p: &mut Prefs, on: bool, _cx: &mut Cx| p.keep_versions = on))
            .row(
                Row::popup(
                    "Delete after",
                    &["One day", "One week", "One month", "Never"],
                    p.delete_after,
                    |p: &mut Prefs, index: usize, _cx: &mut Cx| p.delete_after = index,
                )
                .enabled(p.keep_versions),
            )
            .row(
                Row::button("Clear recent notes", "Clear…", |p: &mut Prefs, _cx: &mut Cx| p.recents_cleared = true)
                    .enabled(!p.recents_cleared),
            ),
        Section::new().row(Row::link("About", "about").icon("info.circle.fill", tint::GRAY)),
    ]
}

/// Shortcuts: the ones that work in every app, and the editing ones.
fn page_shortcuts(prefs: &Entity<Prefs>, cx: &mut Cx) -> Vec<Section<Prefs>> {
    let p = prefs.read(cx);
    vec![
        Section::new()
            .title("In every app")
            .footer("These work while another app is in front.")
            .row(Row::popup(
                "New note",
                &["Option N", "Control N", "Control Option N", "Off"],
                p.new_note,
                |p: &mut Prefs, index: usize, _cx: &mut Cx| p.new_note = index,
            ))
            .row(Row::popup(
                "Search notes",
                &["Option Space", "Control Space", "Off"],
                p.quick_search,
                |p: &mut Prefs, index: usize, _cx: &mut Cx| p.quick_search = index,
            ))
            .row(
                Row::toggle("Start with the clipboard", p.start_with_clipboard, |p: &mut Prefs, on: bool, _cx: &mut Cx| p.start_with_clipboard = on)
                    .subtitle("Pastes what you copied into the new note"),
            ),
        Section::new()
            .title("Editing")
            .row(Row::value("Checklist", "⇧⌘L"))
            .row(Row::value("Close note", "Escape")),
    ]
}

/// Editor: the text's look, spelling and where new notes go.
fn page_editor(prefs: &Entity<Prefs>, cx: &mut Cx) -> Vec<Section<Prefs>> {
    let p = prefs.read(cx);
    vec![
        Section::new()
            .title("Text")
            .row(Row::popup(
                "Font",
                &["System", "Serif", "Monospaced"],
                p.font,
                |p: &mut Prefs, index: usize, _cx: &mut Cx| p.font = index,
            ))
            .row(Row::popup(
                "Size",
                &["12", "14", "16", "18", "21", "24"],
                p.font_size,
                |p: &mut Prefs, index: usize, _cx: &mut Cx| p.font_size = index,
            ))
            .row(Row::value("Line width", "Fits the window")),
        Section::new()
            .title("Writing")
            .footer("New notes go in this folder.")
            .row(Row::toggle("Check spelling", p.check_spelling, |p: &mut Prefs, on: bool, _cx: &mut Cx| {
                p.check_spelling = on
            }))
            .row(Row::toggle("Smart quotes", p.smart_quotes, |p: &mut Prefs, on: bool, _cx: &mut Cx| p.smart_quotes = on))
            .row(Row::field("Default folder", p.folder.as_str(), |p: &mut Prefs, text: &str, _cx: &mut Cx| {
                p.folder = text.to_string()
            })),
    ]
}

/// The scrolling list of recent notes, drawn as its own view edge to edge.
struct Recent {
    prefs: Entity<Prefs>,
}

impl View for Recent {
    fn render(&mut self, cx: &mut Cx) -> Node {
        let dark = cx.is_dark();
        let ink = if dark { Color::WHITE.alpha(0.847) } else { Color::BLACK.alpha(0.847) };
        let secondary = if dark { Color::WHITE.alpha(0.549) } else { Color::BLACK.alpha(0.498) };
        if self.prefs.read(cx).recents_cleared {
            return col()
                .size_full()
                .items_center()
                .justify_center()
                .child(text("Nothing yet").size(13).color(ink));
        }
        list(200)
            .key("recent-list")
            .size_full()
            .grow()
            .item_height(44)
            .indicators()
            .item(move |_: &Recent, i| {
                row()
                    .h_full()
                    .px(20)
                    .gap(12)
                    .items_center()
                    .child(text(NOTES[i % NOTES.len()]).size(13).color(ink).grow().truncate())
                    .child(text(TIMES[i % TIMES.len()]).size(13).color(secondary))
            })
    }
}

/// Account: sync, this Mac's name and the devices signed in.
fn page_account(prefs: &Entity<Prefs>, cx: &mut Cx) -> Vec<Section<Prefs>> {
    let p = prefs.read(cx);
    vec![
        Section::new()
            .row(Row::value("Sync", if p.signed_in { "On" } else { "Off" }))
            .row(Row::value("Email", if p.signed_in { "jane@example.com" } else { "None" }))
            .row(Row::field("Name of this Mac", p.device_name.as_str(), |p: &mut Prefs, text: &str, _cx: &mut Cx| {
                p.device_name = text.to_string()
            })),
        Section::new()
            .title("Devices")
            .footer("Notes sync to every device you sign in on.")
            .row(Row::value("Jane’s MacBook Pro", "This Mac").icon("laptopcomputer", tint::GRAY).subtitle("Synced today at 9:41"))
            .row(Row::value("Desk Mac", "").icon("desktopcomputer", tint::GRAY).subtitle("Synced yesterday at 4:20"))
            .row(Row::value("Jane’s iPhone", "").icon("iphone", tint::GRAY).subtitle("Synced on 12 May"))
            .row(Row::button(
                "Sync this Mac",
                if p.signed_in { "Sign Out…" } else { "Sign In" },
                |p: &mut Prefs, _cx: &mut Cx| p.signed_in = !p.signed_in,
            )),
    ]
}

/// Debug: the build number and a verbose log switch, shown only while Debug is turned on.
fn page_debug(prefs: &Entity<Prefs>, cx: &mut Cx) -> Vec<Section<Prefs>> {
    let p = prefs.read(cx);
    vec![Section::new()
        .row(Row::value("Build", "100"))
        .row(Row::toggle("Verbose log", p.verbose_log, |p: &mut Prefs, on: bool, _cx: &mut Cx| p.verbose_log = on))]
}

/// About: the version, the toolkit it is made with and a way back to Account.
fn page_about(_prefs: &Entity<Prefs>, _cx: &mut Cx) -> Vec<Section<Prefs>> {
    vec![Section::new()
        .row(Row::value("Version", "1.0 (100)"))
        .row(Row::value("Made with", "Coffee"))
        .row(Row::link("Account", "account"))]
}

coffee::app!(|cx: &mut Cx| {
    let prefs = cx.new(Prefs::default());
    let recent = cx.new(Recent { prefs });
    settings(&prefs, &recent).show(cx);
});
