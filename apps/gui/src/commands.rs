use crate::Muzik;
use crate::navigation::{PAGES, Page};
use gpui_kit::component::command::{Command, CommandGroup, CommandItem, CommandState};
use gpui_kit::component::dialog::DialogId;
use gpui_kit::component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
use gpui_kit::component::{IconName, IndexPath, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    Action, App, Entity, KeyBinding, Menu, MenuItem, OperatingSystem, OsAction, WeakEntity, Window,
    actions, rems,
};
use muzik_runner::library_tasks::LibraryTask;
use std::cell::Cell;
use std::rc::Rc;

actions!(
    muzik,
    [
        #[derive(Eq)]
        Quit,
        #[derive(Eq)]
        ShowWorkflow,
        #[derive(Eq)]
        ShowWatchlist,
        #[derive(Eq)]
        ShowLibrary,
        #[derive(Eq)]
        ShowSettings,
        #[derive(Eq)]
        OpenCommands,
        #[derive(Eq)]
        Refresh,
        #[derive(Eq)]
        Minimize,
        #[derive(Eq)]
        Zoom,
        #[derive(Eq)]
        OpenSelected,
        #[derive(Eq)]
        FocusNext,
        #[derive(Eq)]
        FocusPrev
    ]
);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppCommand {
    Show(Page),
    RunWorkflow,
    SearchLibrary,
    Refresh,
    Library(LibraryTask),
}

const ACTIONS: [(AppCommand, &str, IconName, &[&str]); 7] = [
    (
        AppCommand::RunWorkflow,
        "Run workflow",
        IconName::Play,
        &["start"],
    ),
    (
        AppCommand::SearchLibrary,
        "Search the library",
        IconName::Search,
        &["find", "album", "artist"],
    ),
    (
        AppCommand::Refresh,
        "Refresh this page",
        IconName::RefreshCw,
        &["reload"],
    ),
    (
        AppCommand::Library(LibraryTask::ReplayGain),
        LibraryTask::ReplayGain.title(),
        IconName::Cpu,
        &["loudness", "volume", "library"],
    ),
    (
        AppCommand::Library(LibraryTask::Covers),
        LibraryTask::Covers.title(),
        IconName::FolderOpen,
        &["artwork", "album art", "library"],
    ),
    (
        AppCommand::Library(LibraryTask::Mbids),
        LibraryTask::Mbids.title(),
        IconName::Search,
        &["musicbrainz", "match", "library"],
    ),
    (
        AppCommand::Library(LibraryTask::Singletons),
        LibraryTask::Singletons.title(),
        IconName::File,
        &["single", "song", "non-album", "library"],
    ),
];

pub fn page_action(page: Page) -> Box<dyn Action> {
    match page {
        Page::Workflow => Box::new(ShowWorkflow),
        Page::Watchlist => Box::new(ShowWatchlist),
        Page::Library => Box::new(ShowLibrary),
        Page::Settings => Box::new(ShowSettings),
    }
}

pub fn command_at(index: IndexPath) -> Option<AppCommand> {
    match index.section {
        0 => PAGES.get(index.row).map(|info| AppCommand::Show(info.page)),
        1 => ACTIONS.get(index.row).map(|(command, ..)| *command),
        _ => None,
    }
}

pub fn init(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    let macos = cx.platform_info().os == OperatingSystem::Mac;
    let primary = |macos_keys, other_keys| if macos { macos_keys } else { other_keys };
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new(primary("cmd-1", "ctrl-1"), ShowWorkflow, None),
        KeyBinding::new(primary("cmd-2", "ctrl-2"), ShowWatchlist, None),
        KeyBinding::new(primary("cmd-3", "ctrl-3"), ShowLibrary, None),
        KeyBinding::new(primary("cmd-4", "ctrl-4"), ShowSettings, None),
        KeyBinding::new(primary("cmd-,", "ctrl-,"), ShowSettings, None),
        KeyBinding::new(primary("cmd-k", "ctrl-k"), OpenCommands, None),
        KeyBinding::new(primary("cmd-shift-p", "ctrl-shift-p"), OpenCommands, None),
        KeyBinding::new(primary("cmd-r", "ctrl-r"), Refresh, None),
        KeyBinding::new("cmd-m", Minimize, None),
        KeyBinding::new("enter", OpenSelected, Some("DataTable")),
        KeyBinding::new("tab", FocusNext, Some("DataTable")),
        KeyBinding::new("shift-tab", FocusPrev, Some("DataTable")),
    ]);
    cx.set_menus([
        Menu::new("Muzik").items([
            MenuItem::action("Settings…", ShowSettings),
            MenuItem::separator(),
            MenuItem::action("Quit Muzik", Quit),
        ]),
        Menu::new("Edit").items([
            MenuItem::os_action("Undo", Undo, OsAction::Undo),
            MenuItem::os_action("Redo", Redo, OsAction::Redo),
            MenuItem::separator(),
            MenuItem::os_action("Cut", Cut, OsAction::Cut),
            MenuItem::os_action("Copy", Copy, OsAction::Copy),
            MenuItem::os_action("Paste", Paste, OsAction::Paste),
            MenuItem::os_action("Select All", SelectAll, OsAction::SelectAll),
        ]),
        Menu::new("View").items([
            MenuItem::action("Workflow", ShowWorkflow),
            MenuItem::action("Watchlist", ShowWatchlist),
            MenuItem::action("Library", ShowLibrary),
            MenuItem::separator(),
            MenuItem::action("Command Palette…", OpenCommands),
            MenuItem::action("Refresh", Refresh),
        ]),
        Menu::new("Window").items([
            MenuItem::action("Minimize", Minimize),
            MenuItem::action("Zoom", Zoom),
        ]),
    ]);
}

pub fn open_palette(
    state: &Entity<CommandState>,
    view: WeakEntity<Muzik>,
    window: &mut Window,
    cx: &mut App,
) {
    if window.has_active_dialog(cx) {
        return;
    }
    state.update(cx, |state, cx| state.set_query("", window, cx));
    let palette = state.clone();
    let dialog_id: Rc<Cell<Option<DialogId>>> = Rc::new(Cell::new(None));
    let close_id = dialog_id.clone();
    let id = window.open_dialog(cx, move |dialog, _, _| {
        let palette = palette.clone();
        let view = view.clone();
        let close_id = close_id.clone();
        dialog
            .close_button(false)
            .p_0()
            .content(move |content, _, _| {
                let view = view.clone();
                let close_id = close_id.clone();
                content.child(
                    Command::new(&palette)
                        .aria_label("Command palette")
                        .highlight_matches(true)
                        .bordered(false)
                        .placeholder("Go to a page or run a command")
                        .group(
                            CommandGroup::new()
                                .label("Go to")
                                .items(PAGES.iter().map(|info| {
                                    CommandItem::new()
                                        .label(info.label)
                                        .icon(info.icon.clone())
                                        .keywords(info.keywords.iter().copied())
                                        .action(page_action(info.page))
                                })),
                        )
                        .group(
                            CommandGroup::new()
                                .label("Actions")
                                .items(ACTIONS.iter().map(|(command, label, icon, keywords)| {
                                    let item = CommandItem::new()
                                        .label(*label)
                                        .icon(icon.clone())
                                        .keywords(keywords.iter().copied());
                                    if *command == AppCommand::Refresh {
                                        item.action(Box::new(Refresh))
                                    } else {
                                        item
                                    }
                                })),
                        )
                        .max_h(rems(22.))
                        .on_confirm(move |index, window, cx| {
                            if let Some(id) = close_id.get() {
                                window.close_dialog_by_id(id, cx);
                            } else {
                                window.close_dialog(cx);
                            }
                            if let Some(command) = command_at(index) {
                                let _ = view.update(cx, |view, cx| {
                                    view.run_command(command, window, cx);
                                });
                            }
                        }),
                )
            })
    });
    dialog_id.set(Some(id));
    state.update(cx, |state, cx| state.focus(window, cx));
}
