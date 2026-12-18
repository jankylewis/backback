//! The standard macOS window keys (BB-BUG-001): Cmd+M minimizes, Cmd+H hides
//! the app, Cmd+Alt+H hides the others; a Window menu with Minimize and Zoom.
//! The menu bar follows the active window's languages: Debug and C# only
//! while C# is active there (BBEOD33).

use gpui::{App, InteractiveElement, KeyBinding, Menu, MenuItem, Window};

#[derive(Clone, Debug, PartialEq, Default, gpui::Action)]
#[action(namespace = backback)]
pub(crate) struct Minimize;

#[derive(Clone, Debug, PartialEq, Default, gpui::Action)]
#[action(namespace = backback)]
pub(crate) struct Zoom;

#[derive(Clone, Debug, PartialEq, Default, gpui::Action)]
#[action(namespace = backback)]
pub(crate) struct Hide;

#[derive(Clone, Debug, PartialEq, Default, gpui::Action)]
#[action(namespace = backback)]
pub(crate) struct HideOthers;

#[derive(Clone, Debug, PartialEq, Default, gpui::Action)]
#[action(namespace = backback)]
pub(crate) struct ShowAll;

/// App-wide handlers, so the keys work whichever view has focus.
pub(crate) fn register(cx: &mut App) {
    cx.on_action(|_: &Hide, cx: &mut App| cx.hide());
    cx.on_action(|_: &HideOthers, cx: &mut App| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx: &mut App| cx.unhide_other_apps());
}

/// Minimize and Zoom act on the window the key or menu reached, never on
/// `cx.active_window()` (None while another app is active).
pub(crate) fn on_view<E: InteractiveElement>(element: E) -> E {
    element
        .on_action(|_: &Minimize, window: &mut Window, _: &mut App| window.minimize_window())
        .on_action(|_: &Zoom, window: &mut Window, _: &mut App| window.zoom_window())
}

pub(crate) fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-m", Minimize, None),
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("cmd-alt-h", HideOthers, None),
    ]
}

/// The app menu items before Quit.
pub(crate) fn app_items() -> [MenuItem; 6] {
    [
        MenuItem::action("Hide Backback", Hide),
        MenuItem::action("Hide Others", HideOthers),
        MenuItem::action("Show All", ShowAll),
        MenuItem::separator(),
        crate::settings::settings_item(),
        MenuItem::separator(),
    ]
}

pub(crate) fn window_menu() -> Menu {
    Menu::new("Window").items([
        MenuItem::action("Minimize", Minimize),
        MenuItem::action("Zoom", Zoom),
    ])
}

/// The system bar is hidden: backback draws its own, with Back / Forward
/// (BB-FEAT-090); the window buttons sit inside it.
/// A workspace window: its own title bar (BB-FEAT-090), which it drags and
/// zooms itself, so `AppKit` must not: a double click on ← or → zoomed the
/// window (BB-BUG-109).
pub(crate) fn options(
    bounds: gpui::Bounds<gpui::Pixels>,
    root: &std::path::Path,
) -> gpui::WindowOptions {
    gpui::WindowOptions {
        window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
        titlebar: Some(titlebar(root)),
        app_owns_titlebar_drag: true,
        ..Default::default()
    }
}

pub(crate) fn titlebar(root: &std::path::Path) -> gpui::TitlebarOptions {
    gpui::TitlebarOptions {
        title: Some(title(root).into()),
        appears_transparent: true,
        traffic_light_position: Some(gpui::point(gpui::px(12.0), gpui::px(10.0))),
    }
}

/// A workspace window's title, the folder's name as VS Code shows it:
/// macOS lists only titled windows in the Window menu (BB-BUG-048).
pub(crate) fn title(root: &std::path::Path) -> String {
    root.file_name().map_or_else(
        || root.display().to_string(),
        |name: &std::ffi::OsStr| name.to_string_lossy().into_owned(),
    )
}

/// The window's close asks the view first (unsaved tabs ask).
pub(crate) fn install_close_guard(
    window: &gpui::Window,
    view: &gpui::Entity<crate::ExplorerView>,
    cx: &gpui::App,
) {
    let close_view: gpui::Entity<crate::ExplorerView> = view.clone();
    window.on_window_should_close(cx, move |_: &mut gpui::Window, cx: &mut gpui::App| {
        close_view.update(
            cx,
            |state: &mut crate::ExplorerView, cx: &mut gpui::Context<crate::ExplorerView>| {
                state.handle_window_close(cx)
            },
        )
    });
}

/// The menu bar: a workspace window's (`workspace`) adds Debug and C#
/// (Restart Server); the start page has neither.
pub(crate) fn menus(workspace: bool) -> Vec<Menu> {
    use crate::theme::{FollowAppearance, ToggleTheme};
    let view: Menu = Menu::new("View").items(
        [
            MenuItem::action("Toggle Light/Dark Theme", ToggleTheme),
            MenuItem::action("Follow macOS Appearance", FollowAppearance),
            MenuItem::separator(),
            // Ctrl+` shows it, a second time hides it (BB-BUG-047).
            MenuItem::action("Terminal", crate::terminal::ToggleTerminal),
            MenuItem::action("Split Terminal", crate::terminal::SplitTerminal),
            MenuItem::separator(),
        ]
        .into_iter()
        .chain(crate::settings::zoom_menu_items()),
    );
    let build: Menu = Menu::new("Build").items([MenuItem::action(
        "Build Solution",
        crate::run::build::BuildSolution,
    )]);
    let quit: MenuItem = MenuItem::action("Quit Backback", crate::editor::Quit);
    let mut bar: Vec<Menu> = vec![
        Menu::new("Backback").items(app_items().into_iter().chain([quit])),
        super::open::file_menu(),
        view,
        build,
    ];
    if workspace {
        bar.push(crate::run::bb_debug::debug_menu());
        bar.push(Menu::new("C#").items([
            MenuItem::action("Restart Server", crate::RestartServer),
            MenuItem::action("Reload Project", super::open::reload::ReloadProject),
        ]));
    }
    bar.push(window_menu());
    bar
}

/// Show a workspace window's menu bar now (its window opens in front) and
/// each time its window comes to the front again (the start page shows its
/// own). Coming to the front also reads the git branch again (a switch in
/// a terminal shows on return).
pub(crate) fn follow_menus(window: &mut Window, cx: &mut gpui::Context<crate::ExplorerView>) {
    cx.set_menus(menus(true));
    cx.observe_window_activation(
        window,
        |view: &mut crate::ExplorerView,
         window: &mut Window,
         cx: &mut gpui::Context<crate::ExplorerView>| {
            if window.is_window_active() {
                cx.set_menus(menus(true));
                view.branch = crate::editor::current_branch(&view.root);
                cx.notify();
            }
        },
    )
    .detach();
}

/// The status bar: `C#`, then the C# server's state.
pub(crate) fn status_line(view: &crate::ExplorerView) -> String {
    let label: String = view.intel.status_label();
    if label.is_empty() {
        String::from("C#")
    } else {
        format!("C# · {label}")
    }
}

#[cfg(test)]
mod title_tests {
    /// BB-BUG-109: the window owns its title bar's drag and double click,
    /// so a double click on an arrow is never `AppKit`'s zoom.
    #[test]
    fn the_workspace_window_owns_its_title_bar_clicks() {
        let bounds: gpui::Bounds<gpui::Pixels> = gpui::Bounds::new(
            gpui::point(gpui::px(0.0), gpui::px(0.0)),
            gpui::size(gpui::px(800.0), gpui::px(600.0)),
        );
        let options: gpui::WindowOptions =
            super::options(bounds, std::path::Path::new("/tmp/MbTx"));
        assert!(options.app_owns_titlebar_drag);
        assert!(options
            .titlebar
            .is_some_and(|t: gpui::TitlebarOptions| t.appears_transparent));
    }
}
