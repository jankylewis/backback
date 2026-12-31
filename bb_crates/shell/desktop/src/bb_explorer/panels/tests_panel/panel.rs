//! The Explorer panel. Rows are virtualised: only the rows in view (plus the
//! list's overscan) become elements, so a 10,000-entry folder costs the same
//! per frame as a 40-entry one.

use std::ops::Range;

use bb_explorer::Entry;
use bb_ui::bb_theme::Theme;
use gpui::{div, prelude::*, px, uniform_list, AnyElement, Context, IntoElement, Window};

use crate::bb_row_view::{row, RowState};
use crate::{color, ExplorerView};

pub(crate) fn explorer_panel(
    view: &ExplorerView,
    cx: &mut Context<ExplorerView>,
) -> impl IntoElement {
    let count: usize = view.tree.visible().len();
    div()
        .id("explorer-panel")
        .debug_selector(|| "explorer-panel".to_owned())
        .size_full()
        .flex()
        .flex_col()
        .bg(color(view.theme.surface))
        // While the filter takes keys, Enter and the arrows are its own.
        .key_context(if view.name_search.typing {
            "ExplorerFilter"
        } else {
            "Explorer"
        })
        .track_focus(&view.focus)
        .on_key_down(cx.listener(crate::files::names::key))
        .on_action(cx.listener(ExplorerView::move_up))
        .on_action(cx.listener(ExplorerView::move_down))
        .on_action(cx.listener(ExplorerView::move_left))
        .on_action(cx.listener(ExplorerView::move_right))
        .on_action(cx.listener(ExplorerView::open))
        .child(explorer_header(view.theme, cx))
        .child(crate::files::names::row(view, cx))
        .children(crate::files::names::said(view))
        .child(
            div()
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .child(rows_list(view, count, cx))
                .children(crate::editor::panel_bar(
                    view,
                    crate::editor::PanelBar::Explorer,
                    cx,
                )),
        )
        .children(crate::files::menu(view, cx))
}

/// The rows at their full width, the list as wide as the longest, so it
/// scrolls across (BB-FEAT-085); only the rows in view are built.
fn rows_list(
    view: &ExplorerView,
    count: usize,
    cx: &mut Context<ExplorerView>,
) -> impl IntoElement {
    uniform_list(
        "explorer-rows",
        count,
        cx.processor(
            |view: &mut ExplorerView,
             range: Range<usize>,
             window: &mut Window,
             row_cx: &mut Context<ExplorerView>| {
                let wide: f32 = tool_width(view, window, row_cx);
                rows_in(view, (range, wide), row_cx)
            },
        ),
    )
    .track_scroll(&view.explorer_scroll)
    .debug_selector(|| "explorer-rows".to_owned())
    .with_horizontal_sizing_behavior(gpui::ListHorizontalSizingBehavior::Unconstrained)
    .with_width_from_item(longest(view))
    .size_full()
}

/// The visible row that needs the most width: its depth and name.
fn longest(view: &ExplorerView) -> Option<usize> {
    view.tree
        .visible()
        .iter()
        .enumerate()
        .max_by_key(|(_, (depth, entry)): &(usize, &(usize, &Entry))| {
            depth
                .saturating_mul(2)
                .saturating_add(entry.name().chars().count())
        })
        .map(|(index, _): (usize, &(usize, &Entry))| index)
}

fn explorer_header(theme: Theme, cx: &mut Context<ExplorerView>) -> impl IntoElement {
    let tabs: gpui::Div = div().px_3().py_2().child(crate::tests_panel::side_tabs(
        crate::tests_panel::Side::Files,
        theme,
        cx,
    ));
    crate::intel::view::strips::grip(tabs, bb_ui::Pane::Explorer, "EXPLORER", theme)
}

/// Elements for the visible rows in `range` only.
fn rows_in(
    view: &ExplorerView,
    (range, wide): (Range<usize>, f32),
    cx: &mut Context<ExplorerView>,
) -> Vec<AnyElement> {
    let rows: Vec<(usize, &Entry)> = view.tree.visible();
    let first: usize = range.start;
    rows.get(range)
        .unwrap_or(&[])
        .iter()
        .enumerate()
        .map(|(offset, (depth, entry)): (usize, &(usize, &Entry))| {
            let index: usize = first.saturating_add(offset);
            row(index, *depth, entry, row_state(view, index, wide), cx).into_any_element()
        })
        .collect()
}

/// The tool window's width: beside the editor, or in a strip (BB-FEAT-129).
fn tool_width(view: &ExplorerView, window: &Window, cx: &gpui::App) -> f32 {
    let fonts: bb_ui::Typography = crate::settings::typography(cx);
    if fonts.beside_editor() {
        view.panel_width
    } else {
        crate::intel::view::strips::width(view, bb_ui::Pane::Explorer, window, &fonts)
    }
}

/// How the Explorer row at `index` draws, in a tool window this `wide`.
fn row_state(view: &ExplorerView, index: usize, wide: f32) -> RowState {
    RowState {
        selected: index == view.selected,
        panel_width: wide,
        theme: view.theme,
    }
}

/// The tool window's edge: drag it to set the tool window's width.
pub(crate) fn resize_edge(theme: Theme, cx: &mut Context<ExplorerView>) -> impl IntoElement {
    crate::editor::handle(
        crate::editor::Edge::Panel,
        "explorer-resize-edge",
        theme,
        cx,
    )
    .w(px(6.0))
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, Modifiers, Pixels, TestAppContext, VisualTestContext};

    use crate::intel::glue::window_tests::bb_rig::{rig_with, Rig};
    use crate::tests_panel::Side;
    use crate::ExplorerView;

    fn side(rig: &Rig, vcx: &mut VisualTestContext) -> Side {
        rig.view
            .read_with(vcx, |v: &ExplorerView, _: &gpui::App| v.tests.side)
    }

    #[gpui::test]
    fn explorer_and_tests_sit_side_by_side_and_switch_the_panel(cx: &mut TestAppContext) {
        let (rig, vcx): (Rig, &mut VisualTestContext) = rig_with(cx, false, true, "class A {}\n");
        let files: Bounds<Pixels> = vcx.debug_bounds("open-files").unwrap();
        let tests: Bounds<Pixels> = vcx.debug_bounds("open-tests").unwrap();
        assert!(
            tests.left() > files.right() && tests.left() - files.right() < gpui::px(40.0),
            "TESTS right next to EXPLORER: {files:?} {tests:?}"
        );
        vcx.simulate_click(tests.center(), Modifiers::default());
        assert_eq!(side(&rig, vcx), Side::Tests);
        let files: Bounds<Pixels> = vcx
            .debug_bounds("open-files")
            .expect("the tabs on the Tests side too");
        vcx.simulate_click(files.center(), Modifiers::default());
        assert_eq!(side(&rig, vcx), Side::Files);
    }
}
