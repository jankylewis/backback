//! C# only (BB-FEAT-119): the start page has no language row, every
//! workspace window is a C# window (Roslyn starts, the C# and Debug menus
//! show, status `C# · ...`), and only a C# file carries the `C#` tab mark.

use std::path::{Path, PathBuf};

use gpui::{AnyWindowHandle, App, TestAppContext, VisualTestContext, WindowHandle};

use super::super::bb_start::{open, StartPage};
use crate::ExplorerView;

/// A folder with a solution, a C# file and a Markdown file.
fn workspace(base: &Path) -> PathBuf {
    let root: PathBuf = base.join("App");
    for (file, text) in [
        ("App.slnx", "<Solution />"),
        ("src/Program.cs", "class Program {}"),
        ("notes/README.md", "# notes"),
    ] {
        let path: PathBuf = root.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    root.canonicalize().unwrap()
}

/// Launch with `argument` as the command line does.
fn launch_with(cx: &mut TestAppContext, argument: &Path) -> WindowHandle<ExplorerView> {
    cx.update(|cx: &mut App| {
        crate::launch::bind_keys(cx);
        cx.set_menus(crate::launch::menus(false));
    });
    let start: crate::args::Start = crate::args::start_for(argument.to_path_buf(), false);
    assert!(cx.update(|cx: &mut App| crate::launch::open_workspace(&start, cx)));
    cx.run_until_parked();
    cx.windows()
        .into_iter()
        .rev()
        .find_map(|w: AnyWindowHandle| w.downcast::<ExplorerView>())
        .unwrap()
}

fn menu_names(cx: &mut TestAppContext) -> Vec<String> {
    cx.update(|cx: &mut App| cx.get_menus())
        .unwrap_or_default()
        .iter()
        .map(|menu: &gpui::OwnedMenu| menu.name.to_string())
        .collect()
}

#[gpui::test]
fn the_start_page_has_no_language_row(cx: &mut TestAppContext) {
    let page: WindowHandle<StartPage> = cx
        .update(|cx: &mut App| open(Vec::new(), false, cx))
        .unwrap();
    let mut vcx: VisualTestContext = VisualTestContext::from_window(page.into(), cx);
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("start-page-root").is_some());
    assert!(vcx.debug_bounds("start-languages").is_none());
    for key in ["csharp", "rust", "python"] {
        let selector: &'static str = format!("start-tick-{key}").leak();
        assert!(vcx.debug_bounds(selector).is_none(), "{key}");
    }
    let names: Vec<String> = menu_names(cx);
    assert!(!names.contains(&String::from("Debug")), "{names:?}");
}

#[gpui::test]
fn every_workspace_window_is_csharp_its_menus_status_and_tab_marks(cx: &mut TestAppContext) {
    let base: tempfile::TempDir = tempfile::tempdir().unwrap();
    let root: PathBuf = workspace(base.path());
    let window: WindowHandle<ExplorerView> = launch_with(cx, &root.join("src/Program.cs"));
    let names: Vec<String> = menu_names(cx);
    assert!(names.contains(&String::from("C#")), "{names:?}");
    assert!(names.contains(&String::from("Debug")), "{names:?}");
    let file_menu: Vec<String> = cx
        .update(|cx: &mut App| cx.get_menus())
        .unwrap_or_default()
        .into_iter()
        .filter(|menu: &gpui::OwnedMenu| menu.name.as_ref() == "File")
        .flat_map(|menu: gpui::OwnedMenu| menu.items)
        .filter_map(|item: gpui::OwnedMenuItem| match item {
            gpui::OwnedMenuItem::Action { name, .. } => Some(name),
            gpui::OwnedMenuItem::Separator
            | gpui::OwnedMenuItem::Submenu(_)
            | gpui::OwnedMenuItem::SystemMenu(_) => None,
        })
        .collect();
    assert!(
        !file_menu.contains(&String::from("Languages...")),
        "{file_menu:?}"
    );
    let status: String = window
        .read_with(cx, |v: &ExplorerView, _: &App| {
            crate::launch::status_line(v)
        })
        .unwrap();
    assert!(status.starts_with("C#"), "{status}");
    let readme: PathBuf = root.join("notes/README.md");
    window
        .update(
            cx,
            |v: &mut ExplorerView, w: &mut gpui::Window, cx: &mut gpui::Context<ExplorerView>| {
                v.open_file(&readme, w, cx);
            },
        )
        .unwrap();
    cx.run_until_parked();
    let mut vcx: VisualTestContext = VisualTestContext::from_window(window.into(), cx);
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("tab-mark-0-C#").is_some(), "Program.cs");
    assert!(vcx.debug_bounds("tab-mark-1-C#").is_none(), "README.md");
}
