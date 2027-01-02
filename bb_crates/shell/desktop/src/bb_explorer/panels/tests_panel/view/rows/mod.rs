use crate::tests_panel::model::ProjectTests;
use crate::tests_panel::Group;
use crate::ExplorerView;
use bb_testkit::Fqn;
use bb_ui::bb_theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, Context, Window};
use std::path::{Path, PathBuf};

#[path = "bb_groups.rs"]
mod groups;
mod menu;
mod spec;
pub(super) use groups::{building_row, stale_row};
pub(crate) use menu::{menu as test_menu, TestMenu};
pub(crate) use spec::{open_spec, select_spec};
#[cfg(test)]
mod window_tests;

/// The text of a project row. Counts show only once the project has listed
/// tests: tests list on first open, and `(0 / 0 / 0 / 0)` on a project that
/// was never listed read as "no tests found" (BB-BUG-099).
fn project_label(
    marker: &str,
    name: &str,
    project: &ProjectTests,
    counts: (usize, usize, usize, usize),
) -> String {
    if project.specs.is_empty() {
        return format!("{marker} {name}");
    }
    format!(
        "{marker} {name} ({} / {} / {} / {})",
        counts.0, counts.1, counts.2, counts.3
    )
}

pub(super) fn project_row(
    path: PathBuf,
    project: &ProjectTests,
    counts: (usize, usize, usize, usize),
    (theme, running): (Theme, bool),
    cx: &mut Context<ExplorerView>,
) -> AnyElement {
    let name: String = project_name(&path);
    let marker: &str = if project.expanded { "▾" } else { "▸" };
    let run_path: PathBuf = path.clone();
    div()
        .id(format!("test-project-{}", path.display()))
        .debug_selector(|| String::from("test-project"))
        .min_h(px(26.0))
        .px_2()
        .flex()
        .gap_2()
        .cursor_pointer()
        .child({
            // One selector per row: every Cargo member's file is
            // `Cargo.toml`, and a shared one hits whichever row drew last.
            let selector: String = format!("test-project-{name}");
            div()
                .debug_selector(move || selector)
                .child(project_label(marker, &name, project, counts))
        })
        .child(groups::run_or_stop(
            running,
            theme,
            cx,
            move |view: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>| {
                crate::tests_panel::run_project(view, run_path.clone(), window, cx);
            },
        ))
        .on_click(cx.listener(
            move |view: &mut ExplorerView,
                  _: &gpui::ClickEvent,
                  window: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                crate::tests_panel::toggle_project(view, path.clone(), window, cx);
            },
        ))
        .into_any_element()
}

/// The last group heads written, so each head is written once.
#[derive(Default)]
struct Last {
    namespace: String,
    class: String,
    method: String,
}

/// The tree under an open project: namespace, class and parameterised
/// method heads, each foldable (BB-BUG-024), then the specs left open.
pub(super) fn spec_rows(
    view: &ExplorerView,
    path: &Path,
    project: &ProjectTests,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> Vec<AnyElement> {
    let mut rows: Vec<AnyElement> = Vec::new();
    let mut last: Last = Last::default();
    let filter: String = crate::tests_panel::find::lowered(&view.tests.filter);
    let named: &crate::tests_panel::find::Named = view.tests.search.named(&view.tests.filter);
    for (fqn, result) in &project.specs {
        if !crate::tests_panel::find::holds(fqn, &filter, named) {
            continue;
        }
        if !heads(view, (path, fqn), &mut last, (theme, cx), &mut rows) {
            continue;
        }
        let run: menu::Run = menu::Run::of(view, is_running(view, path, fqn), fqn);
        let picked: bool = (view.tests.selected.as_ref())
            .is_some_and(|(p, f): &(PathBuf, Fqn)| p == path && f == fqn);
        if picked {
            view.tests.live.picked_at.set(Some(rows.len()));
        }
        let row: AnyElement = spec::spec_row(
            path.to_path_buf(),
            fqn.clone(),
            (result.as_ref(), run, view.tests.live.seconds()),
            theme,
            cx,
        );
        let lit: gpui::Div = div().when(picked, |d: gpui::Div| d.bg(crate::color(theme.overlay)));
        rows.push(lit.child(row).into_any_element());
    }
    rows
}

/// A revealed test scrolls into sight; its project's rows start at `first`.
pub(super) fn reveal_picked(view: &ExplorerView, first: usize) {
    let live: &crate::tests_panel::actions::Live = &view.tests.live;
    if let Some(at) = live.picked_at.take().filter(|_: &usize| live.reveal.take()) {
        // To the top, under its two heads: the output pane may open in the
        // same frame, and the list's old height would leave it out of sight.
        let row: usize = first.saturating_add(at).saturating_sub(2);
        view.tests.rows_scroll.scroll_to_top_of_item(row);
    }
}

/// Push the heads `fqn` opens; whether its own row shows (no folded head).
fn heads(
    view: &ExplorerView,
    (path, fqn): (&Path, &Fqn),
    last: &mut Last,
    (theme, cx): (Theme, &mut Context<ExplorerView>),
    rows: &mut Vec<AnyElement>,
) -> bool {
    let parts: bb_testkit::FqnParts<'_> = fqn.parts();
    let namespace: Group = Group::Namespace(parts.namespace.to_owned());
    if parts.namespace != last.namespace {
        parts.namespace.clone_into(&mut last.namespace);
        last.class.clear();
        last.method.clear();
        rows.push(groups::group_row(view, path, namespace.clone(), theme, cx));
    }
    let owner: String = if parts.namespace.is_empty() {
        parts.class.to_owned()
    } else {
        format!("{}.{}", parts.namespace, parts.class)
    };
    if view.tests.is_collapsed(path, &namespace) {
        return false;
    }
    let class: Group = Group::Class(owner);
    if parts.class != last.class {
        parts.class.clone_into(&mut last.class);
        last.method.clear();
        rows.push(groups::group_row(view, path, class.clone(), theme, cx));
    }
    if view.tests.is_collapsed(path, &class) {
        return false;
    }
    if !fqn.as_str().contains('(') {
        return true;
    }
    let method: Group = Group::Method(fqn.method().to_owned());
    if fqn.method() != last.method {
        fqn.method().clone_into(&mut last.method);
        rows.push(groups::group_row(view, path, method.clone(), theme, cx));
    }
    !view.tests.is_collapsed(path, &method)
}

pub(super) fn is_running(view: &ExplorerView, path: &Path, fqn: &Fqn) -> bool {
    view.tests
        .running_specs
        .get(path)
        .is_some_and(|names: &std::collections::BTreeSet<Fqn>| names.contains(fqn))
}

/// Whether any spec of `path` whose name starts with `prefix` is running.
pub(super) fn any_running(view: &ExplorerView, path: &Path, prefix: &str) -> bool {
    view.tests
        .running_specs
        .get(path)
        .is_some_and(|names: &std::collections::BTreeSet<Fqn>| {
            names
                .iter()
                .any(|name: &Fqn| name.as_str().starts_with(prefix))
        })
}

/// The rows at their full width, scrolled both ways, with a bar along the
/// bottom while one is wider than the panel (BB-FEAT-085).
pub(super) fn rows_box(
    view: &ExplorerView,
    rows: Vec<AnyElement>,
    cx: &mut Context<ExplorerView>,
) -> AnyElement {
    let wide: Vec<gpui::Div> = rows
        .into_iter()
        .map(|row: AnyElement| {
            div()
                .min_w_full()
                .flex_none()
                .whitespace_nowrap()
                .child(row)
        })
        .collect();
    div()
        .relative()
        .flex_1()
        .min_h(px(0.0))
        .child(
            div()
                .id("test-rows")
                .debug_selector(|| "test-rows".to_owned())
                .size_full()
                .overflow_scroll()
                .track_scroll(&view.tests.rows_scroll)
                .flex()
                .flex_col()
                .items_start()
                .children(wide),
        )
        .children(crate::editor::panel_bar(
            view,
            crate::editor::PanelBar::Tests,
            cx,
        ))
        .into_any_element()
}

/// The row's name: the project's file stem.
pub(super) fn project_name(path: &Path) -> String {
    path.file_stem()
        .map_or_else(String::new, |n: &std::ffi::OsStr| {
            n.to_string_lossy().into_owned()
        })
}
