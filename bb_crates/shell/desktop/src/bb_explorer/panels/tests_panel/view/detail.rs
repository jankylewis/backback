use bb_ui::bb_theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, Context, IntoElement, Window};

use crate::{color, ExplorerView};
use std::path::Path;

pub(super) fn label(text: impl Into<String>, theme: Theme) -> AnyElement {
    div()
        .min_h(px(24.0))
        .px_2()
        .text_color(color(theme.text_dim))
        .child(text.into())
        .into_any_element()
}

/// The row under an open project that shows no test for the filter: a typed
/// filter matches test names only until it is searched (BB-BUG-104).
pub(super) fn no_match(view: &ExplorerView, path: &Path, theme: Theme) -> Option<AnyElement> {
    let text: &str = view.tests.filter.trim();
    if text.is_empty() {
        return None;
    }
    let said: String = if !view.tests.search.searched(text) {
        format!("  No test name holds \"{text}\". Press Enter or ⌕ to search the sources")
    } else if view.tests.search.finding() {
        String::from("  Searching the sources…")
    } else if let Some(test) = crate::tests_panel::find::first_named(&view.tests.search, text) {
        format!("  \"{text}\" is in {test}, not in the last build: Build to list it")
    } else {
        format!("  No test holds \"{text}\"")
    };
    let selector: String = format!("test-project-nomatch-{}", super::rows::project_name(path));
    Some(
        div()
            .debug_selector(move || selector)
            .child(label(said, theme))
            .into_any_element(),
    )
}

/// The text the output box shows: the run's output when Output is open,
/// else the picked test's time, message and stack, else the panel's message.
fn detail_text(view: &ExplorerView) -> String {
    if view.tests.output_open {
        return view.tests.output.clone();
    }
    view.tests.detail.as_ref().map_or_else(
        || view.tests.message.clone().unwrap_or_default(),
        |result: &bb_testkit::SpecResult| {
            format!(
                "{} ms  {}\n{}",
                result.duration.as_millis(),
                result.message.as_deref().unwrap_or_default(),
                result.stack.as_deref().unwrap_or_default()
            )
        },
    )
}

/// The output box under the tests (BB-BUG-102): its top edge drags its
/// height, it scrolls both ways, and Open in tab shows its text in an
/// editor tab to read, select, find and split.
pub(super) fn detail(
    view: &ExplorerView,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> impl IntoElement {
    let text: String = detail_text(view);
    let lines: Vec<AnyElement> = text
        .lines()
        .enumerate()
        .map(|(index, line): (usize, &str)| stack_line(index, line, theme, cx))
        .collect();
    div()
        .flex_none()
        .flex()
        .flex_col()
        .child(
            crate::editor::handle(
                crate::editor::Edge::TestDetail,
                "test-detail-edge",
                theme,
                cx,
            )
            .h(px(crate::editor::HANDLE_PX)),
        )
        .children((!text.trim().is_empty()).then(|| title(theme, cx)))
        .child(
            div()
                .id("test-detail")
                .debug_selector(|| String::from("test-detail"))
                .h(px(view.lines.test_detail_px))
                .overflow_scroll()
                .track_scroll(&view.tests.detail_scroll)
                .flex()
                .flex_col()
                .items_start()
                .children(lines)
                .on_click(cx.listener(
                    |view: &mut ExplorerView,
                     _: &gpui::ClickEvent,
                     window: &mut Window,
                     cx: &mut Context<ExplorerView>| {
                        super::super::navigation::jump(view, window, cx);
                    },
                )),
        )
}

/// The box's title row: Open in tab.
fn title(theme: Theme, cx: &mut Context<ExplorerView>) -> impl IntoElement {
    div().flex().justify_end().px_2().child(
        div()
            .id("test-detail-open-tab")
            .debug_selector(|| String::from("test-detail-open-tab"))
            .text_color(color(theme.accent))
            .cursor_pointer()
            .hover(|el: gpui::StyleRefinement| el.underline())
            .child("Open in tab")
            .on_click(cx.listener(
                |view: &mut ExplorerView,
                 _: &gpui::ClickEvent,
                 _: &mut Window,
                 cx: &mut Context<ExplorerView>| {
                    open_in_tab(view);
                    cx.notify();
                },
            )),
    )
}

/// Open the box's text in a read-only editor tab named for the test.
fn open_in_tab(view: &mut ExplorerView) {
    let name: String = match (&view.tests.detail, view.tests.output_open) {
        (Some(result), false) => format!("{} output", result.fqn.parts().spec),
        _ => String::from("Test output"),
    };
    let dir: std::path::PathBuf = view.root.clone();
    if let Err(error) = view.tabs.open_text(&dir, &name, &detail_text(view)) {
        view.report(&error);
    }
}

/// One line of the detail or output (BBEOD18): a stack frame with a source
/// is a link to its call site; anything else is plain text.
fn stack_line(
    index: usize,
    line: &str,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> AnyElement {
    let row: gpui::Stateful<gpui::Div> = div()
        .id(("stack-line", index))
        .flex_none()
        .min_w_full()
        .px_1()
        .whitespace_nowrap()
        .child(line.to_owned());
    let Some((path, at)): Option<(std::path::PathBuf, usize)> =
        super::super::navigation::frame_place(line)
    else {
        return row.into_any_element();
    };
    row.debug_selector(move || format!("stack-link-{index}"))
        .text_color(color(theme.accent))
        .cursor_pointer()
        .hover(|el: gpui::StyleRefinement| el.underline())
        .on_click(cx.listener(
            move |view: &mut ExplorerView,
                  _: &gpui::ClickEvent,
                  window: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                cx.stop_propagation();
                super::super::navigation::jump_to(view, (&path, at), window, cx);
                cx.notify();
            },
        ))
        .into_any_element()
}

/// The rows under an open project: listing, its error, its tests, or why
/// none shows for the filter.
pub(super) fn open_rows(
    view: &ExplorerView,
    (path, project): (&std::path::Path, &crate::tests_panel::model::ProjectTests),
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> Vec<AnyElement> {
    if project.loading {
        return vec![label("  Discovering tests…", theme)];
    }
    if let Some(error) = &project.error {
        // A list error (a missing pytest's install hint) is read by tests.
        let selector: String = format!("test-project-error-{}", super::rows::project_name(path));
        return vec![div()
            .debug_selector(move || selector)
            .child(label(format!("  {error}"), theme))
            .into_any_element()];
    }
    let specs: Vec<AnyElement> = super::rows::spec_rows(view, path, project, theme, cx);
    if specs.is_empty() {
        return no_match(view, path, theme).into_iter().collect();
    }
    specs
}
