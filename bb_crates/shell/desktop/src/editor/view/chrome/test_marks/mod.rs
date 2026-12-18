//! Test methods in the editor: the gutter's ▶ (`target`) and, as Rider's
//! editor menu, a right-click inside a test method opens Run and Debug for
//! it (BB-FEAT-084).

use super::super::super::bb_tabs::Tab;
use crate::ExplorerView;
use bb_testkit::Fqn;
use gpui::InteractiveElement;
use std::path::PathBuf;

#[path = "bb_code_menu.rs"]
pub(crate) mod code_menu;

pub(crate) fn target(view: &ExplorerView, tab: &Tab, line: usize) -> Option<(PathBuf, Fqn)> {
    let name: &str = tab
        .test_methods
        .iter()
        .find(|method: &&bb_syntax::TestMethod| method.line == line)?
        .name
        .as_str();
    view.tests.model.projects().iter().find_map(
        |(path, project): (&PathBuf, &crate::tests_panel::model::ProjectTests)| {
            let dir: &std::path::Path = path.parent()?;
            if !tab.path.starts_with(dir) {
                return None;
            }
            project
                .specs
                .keys()
                // BB-BUG-065: `method()` is the full name; the source has
                // only the method's own name.
                .find(|fqn: &&Fqn| short_name(fqn) == name)
                .map(|fqn: &Fqn| (path.clone(), fqn.clone()))
        },
    )
}

/// A test's method name without its namespace and class: `Fails` of
/// `Sample.Auth.OutcomeSpec.Fails`.
fn short_name(fqn: &Fqn) -> &str {
    fqn.method().rsplit('.').next().unwrap_or_default()
}

/// The test method holding `line`: the one whose attribute-to-brace span
/// covers it (BB-BUG-074; the nearest one above also took the code after).
fn holding(tab: &Tab, line: usize) -> Option<usize> {
    tab.test_methods
        .iter()
        .find(|method: &&bb_syntax::TestMethod| (method.line..=method.end_line).contains(&line))
        .map(|method: &bb_syntax::TestMethod| method.line)
}

/// A right-click on document line `line`, drawn at screen row `row`, puts the caret on the clicked char and
/// opens the editor's menu: Run and Debug inside a test (BB-FEAT-084, listed
/// or not: BB-BUG-108), and in C# code Find Usages, Go to Definition, Go to
/// Implementation and Rename (BB-FEAT-125).
pub(crate) fn on_right_click(
    row: gpui::Stateful<gpui::Div>,
    (line, at_row): (usize, usize),
    cx: &mut gpui::Context<ExplorerView>,
) -> gpui::Stateful<gpui::Div> {
    row.on_mouse_down(
        gpui::MouseButton::Right,
        cx.listener(
            move |view: &mut ExplorerView,
                  event: &gpui::MouseDownEvent,
                  window: &mut gpui::Window,
                  cx: &mut gpui::Context<ExplorerView>| {
                let Some(tab): Option<&Tab> = view.tabs.active_tab() else {
                    return;
                };
                let code: bool = code_menu::serves(&tab.path);
                let test: Option<(PathBuf, Fqn)> =
                    holding(tab, line).and_then(|declared: usize| {
                        target(view, tab, declared).or_else(|| from_source(tab, declared))
                    });
                if !code && test.is_none() {
                    return;
                }
                cx.stop_propagation();
                caret_under(view, at_row, f32::from(event.position.x), window, cx);
                view.tests.menu = Some(crate::tests_panel::TestMenu {
                    test,
                    code,
                    at: event.position,
                });
                cx.notify();
            },
        ),
    )
}

/// The test at `line` as its source names it: the nearest `.csproj` above
/// the file and `namespace.class.method` (BB-BUG-108).
pub(crate) fn from_source(tab: &Tab, line: usize) -> Option<(PathBuf, Fqn)> {
    let method: &bb_syntax::TestMethod = tab
        .test_methods
        .iter()
        .find(|method: &&bb_syntax::TestMethod| method.line == line)?;
    let full: String = [
        method.namespace.as_str(),
        method.class.as_str(),
        method.name.as_str(),
    ]
    .iter()
    .filter(|part: &&&str| !part.is_empty())
    .copied()
    .collect::<Vec<&str>>()
    .join(".");
    let fqn: Fqn = Fqn::new(&full).ok()?;
    let project: PathBuf = tab.path.ancestors().skip(1).find_map(csproj)?;
    Some((project, fqn))
}

/// The one `.csproj` in `dir`, the first by name when several.
fn csproj(dir: &std::path::Path) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|item: std::fs::DirEntry| item.path())
        .filter(|path: &PathBuf| {
            path.extension()
                .is_some_and(|ext: &std::ffi::OsStr| ext.eq_ignore_ascii_case("csproj"))
        })
        .collect();
    found.sort();
    found.into_iter().next()
}

/// The caret onto the char under the mouse (a left click takes the nearest
/// gap; a right-click names the word clicked), the editor focused.
fn caret_under(
    view: &mut ExplorerView,
    row: usize,
    x: f32,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<ExplorerView>,
) {
    let fonts: bb_ui::Typography = crate::settings::typography(cx);
    let at: Option<bb_text::CharIdx> =
        crate::editor::input::char_at(view, row, x, (window, &fonts), true)
            .or_else(|| crate::editor::input::char_at(view, row, x, (window, &fonts), false));
    view.intel.dismiss();
    if let (Some(document), Some(at)) = (view.tabs.active_mut(), at) {
        if let Err(error) = document.move_to(at, false) {
            view.status = Some(error.to_string());
        }
    }
    window.focus(&view.editor_focus, cx);
}
