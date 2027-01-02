//! BBEOD08: one font and size for every surface; BBEOD14: zoom keys.

fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for item in std::fs::read_dir(dir).unwrap() {
        let path: std::path::PathBuf = item.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path
            .extension()
            .is_some_and(|ext: &std::ffi::OsStr| ext == "rs")
        {
            out.push(path);
        }
    }
}

/// Only the window root sets the font, from the settings: a literal family
/// or size anywhere else makes that surface differ (BB-BUG-002).
#[test]
fn no_surface_sets_its_own_font_family_or_text_size() {
    let root: std::path::PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    sources(&root, &mut files);
    let literal: [&str; 3] = [
        concat!("font_fam", "ily(\""),
        concat!(".text_", "size(px("),
        concat!("gpui::fo", "nt(\""),
    ];
    let offenders: Vec<String> = files
        .iter()
        .filter(|path: &&std::path::PathBuf| {
            let text: String = std::fs::read_to_string(path).unwrap();
            let body: &str = text.split("#[cfg(test)]").next().unwrap_or_default();
            literal.iter().any(|needle: &&str| body.contains(needle))
        })
        .map(|path: &std::path::PathBuf| path.display().to_string())
        .collect();
    assert!(files.len() > 20);
    assert_eq!(offenders, Vec::<String>::new());
}

/// BB-BUG-116: a surface that sets no text colour (the Find box) takes the
/// root's; with none there it was black on a dark theme.
#[gpui::test]
fn every_window_root_gives_its_text_the_theme_colour(cx: &mut gpui::TestAppContext) {
    for theme in bb_ui::ThemeId::all().into_iter().map(bb_ui::ThemeId::theme) {
        let mut root: gpui::Div = cx.update(|cx: &mut gpui::App| super::root(theme, cx));
        let text: Option<gpui::Hsla> = gpui::Styled::style(&mut root).text.color;
        assert_eq!(
            text,
            Some(crate::color(theme.text).into()),
            "{}",
            theme.name
        );
    }
}

fn bound(stroke: &'static str, action: &dyn gpui::Action) -> bool {
    let typed: gpui::Keystroke = gpui::Keystroke::parse(stroke).unwrap();
    super::zoom_bindings()
        .iter()
        .any(|binding: &gpui::KeyBinding| {
            binding.match_keystrokes(std::slice::from_ref(&typed)) == Some(false)
                && binding.action().partial_eq(action)
        })
}

#[test]
fn cmd_plus_minus_and_zero_zoom_the_whole_app() {
    assert!(bound("cmd-=", &super::keys::ZoomIn));
    assert!(bound("cmd--", &super::keys::ZoomOut));
    assert!(bound("cmd-0", &super::keys::ZoomReset));
}

#[test]
fn cmd_comma_opens_settings() {
    assert!(bound("cmd-,", &super::keys::OpenSettings));
}

fn click(vcx: &mut gpui::VisualTestContext, id: &'static str) {
    let at: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}"));
    vcx.simulate_click(at.center(), gpui::Modifiers::default());
}

fn fonts(vcx: &mut gpui::VisualTestContext) -> bb_ui::Typography {
    vcx.update(|_: &mut gpui::Window, cx: &mut gpui::App| super::typography(cx))
}

/// BBEOD08: the Settings window changes size, family, the tool window side
/// and what shows (BB-FEAT-128) live; Reset brings back Menlo 13 on the
/// left with everything shown.
#[gpui::test]
fn the_settings_window_changes_size_family_and_side_live(cx: &mut gpui::TestAppContext) {
    let (_view, vcx): (
        gpui::Entity<super::view::SettingsWindow>,
        &mut gpui::VisualTestContext,
    ) = cx.add_window_view(
        |_: &mut gpui::Window, _: &mut gpui::Context<super::view::SettingsWindow>| {
            super::view::SettingsWindow::with_families(vec!["Menlo".into(), "Monaco".into()])
        },
    );
    vcx.run_until_parked();
    click(vcx, "size-up");
    assert_eq!(fonts(vcx).base, 14.0);
    click(vcx, "font-Monaco");
    assert_eq!(fonts(vcx).family, "Monaco");
    click(vcx, "side-right");
    assert!(fonts(vcx).panel_right);
    for (name, on) in [
        ("explorer", (false, true, true)),
        ("tests", (true, false, true)),
        ("output", (true, true, false)),
    ] {
        click(vcx, format!("show-{name}-off").leak());
        let shown: bb_ui::Shown = fonts(vcx).shown;
        assert_eq!((shown.explorer, shown.tests, shown.output), on, "{name}");
        click(vcx, format!("show-{name}-on").leak());
        assert_eq!(fonts(vcx).shown, bb_ui::Shown::default(), "{name}");
    }
    click(vcx, "show-output-off");
    click(vcx, "reset");
    assert_eq!(fonts(vcx), bb_ui::Typography::default());
}

/// BB-FEAT-128: the window opens tall enough for its font, so the last row
/// shows without a scroll; at 18 pt "Output pane" was below its edge.
#[gpui::test]
fn the_settings_window_opens_with_every_row_in_view(cx: &mut gpui::TestAppContext) {
    for (base, zoom) in [(13.0, 0), (15.0, 3), (8.0, 0)] {
        let opened: Option<gpui::AnyWindowHandle> = cx.update(|cx: &mut gpui::App| {
            let fonts: bb_ui::Typography = bb_ui::Typography {
                base,
                zoom,
                ..bb_ui::Typography::default()
            };
            super::apply(cx, fonts);
            let before: Vec<gpui::AnyWindowHandle> = cx.windows();
            super::view::open(cx);
            cx.windows()
                .into_iter()
                .find(|window: &gpui::AnyWindowHandle| !before.contains(window))
        });
        let mut vcx: gpui::VisualTestContext =
            gpui::VisualTestContext::from_window(opened.unwrap(), cx);
        vcx.run_until_parked();
        let height: gpui::Pixels = vcx
            .update(|window: &mut gpui::Window, _: &mut gpui::App| window.viewport_size().height);
        let last: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("reset").unwrap();
        assert!(
            last.bottom() <= height,
            "{base}+{zoom}: {last:?} in {height}"
        );
        let first: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("show-explorer-on").unwrap();
        let next: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("show-tests-on").unwrap();
        let gap: gpui::Pixels = next.top() - first.bottom();
        assert_eq!(gap, gpui::px(6.0), "{base}+{zoom}: a name on one line");
    }
}

fn drawn_theme(
    cx: &mut gpui::TestAppContext,
    view: &gpui::Entity<crate::ExplorerView>,
) -> bb_ui::Theme {
    cx.run_until_parked();
    view.read_with(cx, |v: &crate::ExplorerView, _: &gpui::App| v.theme)
}

/// Send `action` to the workspace window, focused as a real one is.
fn send(
    cx: &mut gpui::TestAppContext,
    workspace: gpui::WindowHandle<crate::ExplorerView>,
    action: Box<dyn gpui::Action>,
) {
    let sent: gpui::Result<()> = workspace.update(
        cx,
        |v: &mut crate::ExplorerView,
         window: &mut gpui::Window,
         cx: &mut gpui::Context<crate::ExplorerView>| {
            window.focus(&v.focus, cx);
            window.dispatch_action(action, cx);
        },
    );
    sent.unwrap();
}

/// BB-FEAT-121: a theme picked in Settings is saved and every open window
/// redraws with it; the View menu's toggle and Follow macOS save theirs.
#[gpui::test]
fn a_theme_picked_in_settings_redraws_every_window(cx: &mut gpui::TestAppContext) {
    let dir: tempfile::TempDir = tempfile::tempdir().unwrap();
    let root: std::path::PathBuf = dir.path().canonicalize().unwrap();
    let tree: bb_explorer::Explorer = bb_explorer::Explorer::open(&root).unwrap();
    let workspace: gpui::WindowHandle<crate::ExplorerView> = cx.add_window(
        |_: &mut gpui::Window, cx: &mut gpui::Context<crate::ExplorerView>| {
            crate::launch::fresh_view(tree, (root, true), gpui::WindowAppearance::Dark, cx)
        },
    );
    let view: gpui::Entity<crate::ExplorerView> = workspace.root(cx).unwrap();
    let before: bb_ui::Theme = drawn_theme(cx, &view);
    assert!(
        before.name.starts_with("backback"),
        "no pick follows macOS: {}",
        before.name
    );
    let (_settings, vcx): (
        gpui::Entity<super::view::SettingsWindow>,
        &mut gpui::VisualTestContext,
    ) = cx.add_window_view(
        |_: &mut gpui::Window, _: &mut gpui::Context<super::view::SettingsWindow>| {
            super::view::SettingsWindow::with_families(vec!["Menlo".into()])
        },
    );
    vcx.run_until_parked();
    for id in bb_ui::ThemeId::all() {
        click(vcx, format!("theme-{}", id.key()).leak());
        assert_eq!(fonts(vcx).theme, Some(id));
    }
    click(vcx, "theme-dracula");
    assert_eq!(drawn_theme(cx, &view).name, "Dracula");
    send(cx, workspace, Box::new(crate::theme::ToggleTheme));
    assert_eq!(
        drawn_theme(cx, &view),
        bb_ui::bb_theme::LIGHT,
        "a dark pick toggles to light"
    );
    assert_eq!(
        super::typography(&cx.app.borrow()).theme,
        Some(bb_ui::ThemeId::own(bb_ui::ThemeKind::Light))
    );
    send(cx, workspace, Box::new(crate::theme::FollowAppearance));
    assert_eq!(super::typography(&cx.app.borrow()).theme, None);
}
