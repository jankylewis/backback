use bb_ui::bb_theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, Context, IntoElement, Window};

use crate::{color, ExplorerView};

#[path = "bb_controls.rs"]
mod controls;
mod rows;
use rows::{any_running, project_row};
pub(crate) use rows::{open_spec, select_spec, test_menu, TestMenu};
mod detail;
use controls::filter_key;
pub(crate) use controls::side_tabs;
pub(crate) use detail::{bb_select::OutputPane, output_pane};
use detail::{label, open_rows};

pub(crate) fn panel(view: &ExplorerView, cx: &mut Context<ExplorerView>) -> impl IntoElement {
    let theme: Theme = view.theme;
    let rows: Vec<AnyElement> = project_rows(view, theme, cx);
    div()
        .id("tests-panel")
        .debug_selector(|| String::from("tests-panel"))
        .size_full()
        .flex()
        .flex_col()
        .bg(color(theme.surface))
        .text_color(color(theme.text))
        .track_focus(&view.focus)
        .on_key_down(cx.listener(filter_key))
        .child(header(view, theme, cx))
        .child(toolbar(view, theme, cx))
        .child(filter(view, theme, cx))
        .child(settings_picker(view, cx))
        .child(rows::rows_box(view, rows, cx))
}

fn project_rows(
    view: &ExplorerView,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> Vec<AnyElement> {
    let mut rows: Vec<AnyElement> = Vec::new();
    if view.tests.scan == super::Scan::Running {
        rows.push(label("Discovering projects…", theme));
    }
    for (path, project) in view.tests.model.projects() {
        let running: bool =
            view.tests.busy.as_deref() == Some(path.as_path()) || any_running(view, path, "");
        rows.push(project_row(
            path.clone(),
            project,
            view.tests.model.counts(path),
            (theme, running),
            cx,
        ));
        if let Some(started) = project.building {
            rows.push(rows::building_row(path, started, theme));
        } else if project.stale {
            rows.push(rows::stale_row(path.clone(), theme, cx));
        }
        if project.expanded {
            let first: usize = rows.len();
            rows.extend(open_rows(view, (path, project), theme, cx));
            rows::reveal_picked(view, first);
        }
    }
    rows
}

/// The filter row: its text (with a caret while keys go to it) and what the
/// search over the projects not listed yet is doing.
fn filter(view: &ExplorerView, theme: Theme, cx: &mut Context<ExplorerView>) -> impl IntoElement {
    div()
        .id("test-filter")
        .debug_selector(|| String::from("test-filter"))
        .px_2()
        .min_h(px(28.0))
        .flex()
        .gap_2()
        .overflow_hidden()
        .bg(color(theme.overlay))
        .child(div().flex_none().child("Filter:"))
        .child(controls::filter_query(view))
        .children(super::find::hint(view).map(|text: &str| {
            // BB-BUG-104: the hint gives up its room first, never the text.
            div()
                .debug_selector(|| String::from("test-filter-hint"))
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_color(color(theme.text_dim))
                .child(text)
        }))
        .child(controls::search_icon(view, theme, cx))
        .on_click(cx.listener(
            |view: &mut ExplorerView,
             _: &gpui::ClickEvent,
             window: &mut Window,
             cx: &mut Context<ExplorerView>| {
                view.tests.input = super::Input::Filter;
                view.tests.filter_scroll.scroll_to_item(1);
                window.focus(&view.focus, cx);
                cx.notify();
            },
        ))
}

fn settings_picker(view: &ExplorerView, cx: &mut Context<ExplorerView>) -> impl IntoElement {
    div()
        .id("runsettings-picker")
        .px_2()
        .child(format!("Runsettings: {}", view.tests.settings_label()))
        .on_click(cx.listener(
            |view: &mut ExplorerView,
             _: &gpui::ClickEvent,
             _: &mut Window,
             cx: &mut Context<ExplorerView>| {
                view.tests.settings_index =
                    (view.tests.settings_index + 1) % (view.tests.settings_choices.len() + 1);
                cx.notify();
            },
        ))
}

fn header(view: &ExplorerView, theme: Theme, cx: &mut Context<ExplorerView>) -> impl IntoElement {
    let row: gpui::Div = div()
        .px_2()
        .py_2()
        .flex()
        .justify_between()
        .child(side_tabs(super::Side::Tests, theme, cx))
        .child(
            div()
                .debug_selector(|| "tests-live".to_owned())
                .min_w_0()
                .pl_2()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(if view.tests.busy.is_some() {
                    view.tests.live.header()
                } else {
                    String::new()
                }),
        );
    crate::intel::view::strips::grip(row, bb_ui::Pane::Explorer, "TESTS", theme)
}

fn toolbar(view: &ExplorerView, theme: Theme, cx: &mut Context<ExplorerView>) -> impl IntoElement {
    div()
        .px_2()
        .flex()
        .gap_2()
        .child(button(
            "Run failed",
            theme,
            cx,
            |view: &mut ExplorerView,
             _: &gpui::ClickEvent,
             window: &mut Window,
             cx: &mut Context<ExplorerView>| {
                super::run_failed(view, window, cx);
            },
        ))
        .when(view.tests.busy.is_some(), |bar: gpui::Div| {
            bar.child(
                div()
                    .debug_selector(|| String::from("tests-stop"))
                    .text_color(color(theme.error))
                    .child(button(
                        "■ Stop",
                        theme,
                        cx,
                        |view: &mut ExplorerView,
                         _: &gpui::ClickEvent,
                         _: &mut Window,
                         cx: &mut Context<ExplorerView>| {
                            super::stop(view, cx);
                        },
                    )),
            )
        })
        .child(toolbar_extra(view, theme, cx))
}

fn toolbar_extra(
    view: &ExplorerView,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> impl IntoElement {
    div()
        .flex()
        .gap_2()
        .child(button(
            "Category",
            theme,
            cx,
            |view: &mut ExplorerView,
             _: &gpui::ClickEvent,
             window: &mut Window,
             cx: &mut Context<ExplorerView>| {
                view.tests.input = super::Input::Category;
                window.focus(&view.focus, cx);
                cx.notify();
            },
        ))
        .child(button(
            "Output",
            theme,
            cx,
            |view: &mut ExplorerView,
             _: &gpui::ClickEvent,
             _: &mut Window,
             cx: &mut Context<ExplorerView>| {
                detail::toggle_output(view, cx);
            },
        ))
        .child(if view.tests.input == super::Input::Category {
            format!("{}▌", view.tests.category)
        } else {
            view.tests.category.clone()
        })
}

pub(super) fn button(
    title: &'static str,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
    action: impl Fn(&mut ExplorerView, &gpui::ClickEvent, &mut Window, &mut Context<ExplorerView>)
        + 'static,
) -> impl IntoElement {
    div()
        .id(title)
        .debug_selector(move || format!("toolbar-{title}"))
        .cursor_pointer()
        .text_color(color(theme.accent))
        .child(title)
        .on_click(cx.listener(
            move |view: &mut ExplorerView,
                  event: &gpui::ClickEvent,
                  window: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                cx.stop_propagation();
                action(view, event, window, cx);
            },
        ))
}
