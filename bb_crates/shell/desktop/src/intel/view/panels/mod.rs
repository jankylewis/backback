//! The panel under the editor: rename preview, references, Find in Files
//! or Problems. A row click goes to its place. Rows keep their full width and the list scrolls both ways, the
//! match first and its path after it (BB-BUG-044).

use std::path::Path;

use bb_intel::{DocUri, FileChange, TextChange};
use bb_ui::bb_theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, ClickEvent, Context, IntoElement, Window};

use crate::intel::bb_worker::protocol::Place;
use crate::intel::glue::jump;
use crate::intel::model::popups::{Front, PlacesPanel, RenamePreview};
use crate::{color, ExplorerView};
pub(crate) mod bb_nav;
mod problems;
#[cfg(test)]
mod window_tests;

/// Whether the panel has something to show.
pub(crate) fn shows(view: &ExplorerView) -> bool {
    crate::run::bb_debug::view::shows(view) || results_open(view)
}

/// Whether a rename preview, references or Problems is open.
pub(crate) fn results_open(view: &ExplorerView) -> bool {
    view.intel.rename_preview.is_some()
        || view.intel.references.is_some()
        || view.intel.problems_open
}

/// Whether Debug is the one to draw: results asked for after it are in front
/// of it (BB-BUG-115), and a rename preview always is, as Enter applies it.
fn debug_in_front(view: &ExplorerView) -> bool {
    let asked: bool = match view.intel.front {
        Front::Debug => false,
        Front::Places => view.intel.references.is_some(),
        Front::Problems => view.intel.problems_open,
    };
    !asked && view.intel.rename_preview.is_none()
}

/// The panel to show, if any: a rename preview, else the last one asked for
/// of Debug, references and Problems.
pub(crate) fn bottom(view: &ExplorerView, cx: &mut Context<ExplorerView>) -> Option<AnyElement> {
    if debug_in_front(view) {
        if let Some(debug) = crate::run::bb_debug::view::panel(view, cx) {
            return Some(debug);
        }
    }
    let problems: bool = view.intel.problems_open && view.intel.front == Front::Problems;
    let theme: Theme = view.theme;
    let (title, rows): (String, Vec<AnyElement>) = if let Some(plan) = &view.intel.rename_preview {
        rename_rows(plan, &view.root, theme)
    } else if let Some(panel) = view
        .intel
        .references
        .as_ref()
        .filter(|_: &&PlacesPanel| !problems)
    {
        (panel.title.clone(), place_rows(view, panel, cx))
    } else if view.intel.problems_open {
        problems::problem_rows(view, theme, cx)
    } else {
        return None;
    };
    Some(
        div()
            .id("intel-panel")
            .debug_selector(|| "intel-panel".to_owned())
            .size_full()
            .flex()
            .flex_col()
            .bg(color(theme.surface))
            .text_color(color(theme.text))
            .child(super::strips::grip(
                bb_nav::title_bar(view, title.clone(), theme, cx),
                bb_ui::Pane::Results,
                &title,
                theme,
            ))
            .child(row_list(view, rows))
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(take_keys))
            .into_any_element(),
    )
}

fn place_rows(
    view: &ExplorerView,
    panel: &PlacesPanel,
    cx: &mut Context<ExplorerView>,
) -> Vec<AnyElement> {
    panel
        .places
        .iter()
        .enumerate()
        .map(|(i, place): (usize, &Place)| {
            let at: (usize, bool) = (i, i == panel.pick.selected);
            place_row(at, place.clone(), &view.root, view.theme, cx)
        })
        .collect()
}

/// The rows, scrolled both ways: a row keeps its full width (BB-BUG-044).
fn row_list(view: &ExplorerView, rows: Vec<AnyElement>) -> impl IntoElement {
    div()
        .id("intel-rows")
        .debug_selector(|| "intel-rows".to_owned())
        .flex_1()
        .min_h(px(0.0))
        .overflow_scroll()
        .track_scroll(&view.intel.rows_scroll)
        .flex()
        .flex_col()
        .items_start()
        .children(rows)
}

fn short(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

pub(super) fn place_row(
    (index, selected): (usize, bool),
    place: Place,
    root: &Path,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> AnyElement {
    let name: String = match &place.location.uri {
        DocUri::File(path) => short(path.as_path(), root),
        DocUri::Virtual(uri) => uri.clone(),
    };
    let line: u32 = place.location.span.start.line.saturating_add(1);
    let column: u32 = place.location.span.start.character.saturating_add(1);
    let place_text: String = format!("{name}:{line}:{column}");
    div()
        .id(("place", index))
        .debug_selector(move || format!("place-{index}"))
        .min_h(px(20.0))
        .min_w_full()
        .flex_none()
        .flex()
        .items_center()
        .whitespace_nowrap()
        .px_2()
        .when(selected, |row: gpui::Stateful<gpui::Div>| {
            row.bg(color(theme.overlay))
        })
        .hover(|el: gpui::StyleRefinement| el.bg(color(theme.overlay)))
        .child(
            div()
                .debug_selector(move || format!("place-text-{index}"))
                .child(place.preview.trim().to_owned()),
        )
        .child(
            div()
                .debug_selector(move || format!("place-path-{index}"))
                .ml_4()
                .text_color(color(theme.text_dim))
                .child(place_text),
        )
        .on_click(cx.listener(
            move |view: &mut ExplorerView,
                  _: &ClickEvent,
                  window: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                choose_place(view, index, &place, window, cx);
            },
        ))
        .into_any_element()
}

fn choose_place(
    view: &mut ExplorerView,
    index: usize,
    place: &Place,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    jump(view, place, window, cx);
    if let Some(panel) = view.intel.references.as_mut() {
        panel.pick.selected = index;
    }
    cx.notify();
}

/// The ✕: closes the rename preview, references, Find in Files and
/// Problems alike, as Esc does (BB-BUG-047).
pub(crate) fn close(view: &mut ExplorerView, _: &mut Window, _: &mut Context<ExplorerView>) {
    view.intel.rename_preview = None;
    view.intel.references = None;
    view.intel.problems_open = false;
}

/// A click on the panel gives the keys to the editor, so Esc closes the
/// panel even after the terminal had them (BB-BUG-096).
fn take_keys(
    view: &mut ExplorerView,
    _: &gpui::MouseDownEvent,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    window.focus(&view.editor_focus, cx);
}

fn rename_rows(plan: &RenamePreview, root: &Path, theme: Theme) -> (String, Vec<AnyElement>) {
    let (files, edits): (usize, usize) = plan.counts();
    let title: String = format!(
        "Rename to '{}': {edits} edits in {files} files (Enter: apply, Esc: cancel)",
        plan.name
    );
    let rows: Vec<AnyElement> = plan
        .changes
        .iter()
        .map(|change: &FileChange| {
            let text: String = match change {
                FileChange::Edit { uri, changes } => {
                    let lines: Vec<String> = changes
                        .iter()
                        .map(|c: &TextChange| c.span.start.line.saturating_add(1).to_string())
                        .collect();
                    format!("{}  lines {}", uri_name(uri, root), lines.join(", "))
                }
                FileChange::Create(uri) => format!("create {}", uri_name(uri, root)),
                FileChange::Rename { from, to } => {
                    format!("move {} -> {}", uri_name(from, root), uri_name(to, root))
                }
                FileChange::Delete(uri) => format!("delete {}", uri_name(uri, root)),
            };
            super::one_line(20.0)
                .px_2()
                .text_color(color(theme.text))
                .child(text)
                .into_any_element()
        })
        .collect();
    (title, rows)
}

fn uri_name(uri: &DocUri, root: &Path) -> String {
    match uri {
        DocUri::File(path) => short(path.as_path(), root),
        DocUri::Virtual(name) => name.clone(),
    }
}
