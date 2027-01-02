//! The Debug panel under the editor while a session lives: the program's
//! output while it builds or runs; when paused, Call Stack next to
//! Variables (as in VS Code), under the exception the program stopped on,
//! if any. A frame with source opens its call site on a click; frames
//! without source (the framework) are listed, greyed. The title row carries
//! the two exception ticks (`ticks`).

use std::path::Path;

use bb_ui::bb_theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, ClickEvent, Context, Window};

mod bb_vars;
pub(crate) mod stale;
#[cfg(test)]
mod tests;
mod ticks;

pub(crate) use bb_vars::bb_copy::{keep_keys, VarCopy};
pub(crate) use bb_vars::VarTree;

use super::notes::select_frame;
use crate::editor::PanelBar;
use crate::intel::view::one_line;
use crate::run::bb_debug::session::control::{Live, Phase};
use crate::run::bb_debug::session::{Frame, Var};
use crate::{color, ExplorerView};
use ticks::title_row;

/// Whether a session lives and its panel is not hidden.
pub(crate) fn shows(view: &ExplorerView) -> bool {
    view.debug.live.as_ref().is_some_and(|l: &Live| !l.hidden)
}

/// The panel, if a session lives.
pub(crate) fn panel(view: &ExplorerView, cx: &mut Context<ExplorerView>) -> Option<AnyElement> {
    let live: &Live = view.debug.live.as_ref().filter(|l: &&Live| !l.hidden)?;
    let theme: Theme = view.theme;
    let body: AnyElement = match &live.phase {
        Phase::Building | Phase::Running => super::notes::output(live, theme),
        Phase::Stopped {
            frames,
            selected,
            vars,
            exception,
        } => paused(
            view,
            (frames.as_slice(), *selected, vars.as_slice()),
            exception.as_deref(),
            theme,
            cx,
        ),
    };
    Some(
        div()
            .id("debug-panel")
            .debug_selector(|| "debug-panel".to_owned())
            .size_full()
            .flex()
            .flex_col()
            .bg(color(theme.surface))
            .text_color(color(theme.text))
            .child(crate::intel::view::strips::grip(
                title_row(view, title(live), theme, cx),
                bb_ui::Pane::Results,
                &title(live),
                theme,
            ))
            .child(body)
            .into_any_element(),
    )
}

/// `Debug: <project> building | running | paused [on an exception]`.
fn title(live: &Live) -> String {
    match &live.phase {
        Phase::Building => format!("Debug: building {}", live.label),
        Phase::Running => format!("Debug: {} running", live.label),
        Phase::Stopped {
            exception: Some(_), ..
        } => format!("Debug: {} paused on an exception", live.label),
        Phase::Stopped {
            exception: None, ..
        } => format!("Debug: {} paused", live.label),
    }
}

/// Paused: the exception, if any, above Call Stack next to Variables.
fn paused(
    view: &ExplorerView,
    (frames, selected, vars): (&[Frame], usize, &[Var]),
    exception: Option<&str>,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .children(exception.map(|what: &str| exception_row(what, theme)))
        .child(
            div()
                .flex()
                .flex_1()
                .min_h(px(0.0))
                .child(stack(view, (frames, selected), theme, cx))
                .child(variables(view, vars, theme, cx)),
        )
        .into_any_element()
}

/// A heading over its rows; the rows keep their full width and scroll both
/// ways, with a bar along the bottom while one is wider (BB-FEAT-085).
fn column(
    view: &ExplorerView,
    (heading, which): (&str, PanelBar),
    rows: Vec<AnyElement>,
    cx: &mut Context<ExplorerView>,
) -> gpui::Div {
    let scroll: gpui::ScrollHandle = which.scroll(view);
    let id: &'static str = which.rows_id();
    div()
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .flex_col()
        .px_2()
        .child(
            one_line(20.0)
                .text_color(color(view.theme.text_dim))
                .child(heading.to_owned()),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .child(
                    div()
                        .id(id)
                        .debug_selector(move || id.to_owned())
                        .size_full()
                        .overflow_scroll()
                        .track_scroll(&scroll)
                        .flex()
                        .flex_col()
                        .items_start()
                        .children(rows),
                )
                .children(crate::editor::panel_bar(view, which, cx)),
        )
}

/// A row at its full width: no ellipsis, at least the column's width.
fn wide_row() -> gpui::Div {
    div()
        .min_h(px(20.0))
        .min_w_full()
        .flex_none()
        .flex()
        .items_center()
        .whitespace_nowrap()
}

fn stack(
    view: &ExplorerView,
    (frames, selected): (&[Frame], usize),
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> gpui::Div {
    let rows: Vec<AnyElement> = frames
        .iter()
        .enumerate()
        .map(|(index, frame): (usize, &Frame)| {
            frame_row(index, frame, (index == selected, &view.root), theme, cx)
        })
        .collect();
    column(view, ("CALL STACK", PanelBar::Stack), rows, cx)
}

fn frame_row(
    index: usize,
    frame: &Frame,
    (picked, root): (bool, &Path),
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> AnyElement {
    let place: String = frame.path.as_deref().map_or_else(
        || String::from("no source"),
        |path: &Path| {
            let short: &Path = path.strip_prefix(root).unwrap_or(path);
            format!("{}:{}", short.display(), frame.line.saturating_add(1))
        },
    );
    let row: gpui::Stateful<gpui::Div> = wide_row()
        .id(("frame", index))
        .debug_selector(move || format!("debug-frame-{index}"))
        .gap_2()
        .when(picked, |row: gpui::Stateful<gpui::Div>| {
            row.bg(color(theme.overlay))
        })
        .child(frame.name.clone())
        .child(div().text_color(color(theme.text_dim)).child(place));
    if frame.path.is_none() {
        return row.text_color(color(theme.text_dim)).into_any_element();
    }
    row.cursor_pointer()
        .hover(|el: gpui::StyleRefinement| el.bg(color(theme.overlay)))
        .on_click(cx.listener(
            move |view: &mut ExplorerView,
                  _: &ClickEvent,
                  window: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                select_frame(view, index, window, cx);
                cx.notify();
            },
        ))
        .into_any_element()
}

fn variables(
    view: &ExplorerView,
    vars: &[Var],
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> gpui::Div {
    let mut rows: Vec<AnyElement> = stale::notice_row(view, theme).into_iter().collect();
    rows.extend(view.debug.tree.rows(vars).into_iter().enumerate().map(
        |(index, row): (usize, bb_vars::Row)| {
            let picked: bool = view.debug.copy.lights(&row.path);
            bb_vars::row(index, row, picked, theme, cx)
        },
    ));
    let column: gpui::Div = column(view, ("VARIABLES", PanelBar::Vars), rows, cx);
    bb_vars::bb_copy::column(view, column, cx)
}

/// The exception paused on, above the stack, in the error colour.
fn exception_row(what: &str, theme: Theme) -> AnyElement {
    one_line(20.0)
        .id("debug-exception")
        .debug_selector(|| "debug-exception".to_owned())
        .px_2()
        .text_color(color(theme.error))
        .child(what.to_owned())
        .into_any_element()
}
