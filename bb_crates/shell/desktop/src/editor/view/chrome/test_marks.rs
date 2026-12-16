//! Test methods in the editor: the gutter's ▶ (`target`) and, as Rider's
//! editor menu, a right-click inside a test method opens Run and Debug for
//! it (BB-FEAT-084).

use super::super::super::bb_tabs::Tab;
use crate::ExplorerView;
use bb_testkit::Fqn;
use gpui::InteractiveElement;
use std::path::PathBuf;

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

/// `row` (editor line `line`) opens its test's Run / Debug menu on a
/// right-click, listed or not (BB-BUG-108): before the project is listed,
/// or when its last build lacks the test, the name comes from the source and
/// Run builds first.
pub(crate) fn on_right_click(
    row: gpui::Stateful<gpui::Div>,
    line: usize,
    cx: &mut gpui::Context<ExplorerView>,
) -> gpui::Stateful<gpui::Div> {
    row.on_mouse_down(
        gpui::MouseButton::Right,
        cx.listener(
            move |view: &mut ExplorerView,
                  event: &gpui::MouseDownEvent,
                  _: &mut gpui::Window,
                  cx: &mut gpui::Context<ExplorerView>| {
                let Some(tab): Option<&Tab> = view.tabs.active_tab() else {
                    return;
                };
                let Some(declared): Option<usize> = holding(tab, line) else {
                    return;
                };
                cx.stop_propagation();
                let found: Option<(PathBuf, Fqn)> =
                    target(view, tab, declared).or_else(|| from_source(tab, declared));
                if let Some((path, fqn)) = found {
                    view.tests.menu = Some(crate::tests_panel::TestMenu {
                        path,
                        fqn,
                        at: event.position,
                    });
                } else {
                    view.status = Some(String::from(
                        "No project (.csproj) holds this file: nothing to run",
                    ));
                }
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
