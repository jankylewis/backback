//! The output pane (BB-FEAT-128): a test's output or failure, across the
//! whole window under the editor and the tool window until it is dropped
//! elsewhere (BB-FEAT-129). Long lines follow Settings > Word wrap, and
//! Settings (or Hide) turns it off.

pub(super) mod bb_select;
mod list;
mod mouse;
mod rows;

use std::borrow::Cow;

use bb_ui::{bb_theme::Theme, Typography};
use gpui::{div, prelude::*, px, uniform_list, AnyElement, Context, FocusHandle, Window};

use crate::tests_panel::TestsState;
use crate::{color, ExplorerView};
use bb_select::OutputPane;
pub(super) use list::{label, open_rows};

/// Whether the pane shows the run's output: Output is open, and the run
/// goes on or printed something.
fn shows_run(tests: &TestsState) -> bool {
    tests.output_open && (tests.busy.is_some() || !tests.output.trim().is_empty())
}

impl TestsState {
    /// Whether the pane has something to show, or a test runs.
    pub(crate) fn has_output(&self) -> bool {
        let said: bool = self
            .message
            .as_deref()
            .is_some_and(|text: &str| !text.trim().is_empty());
        shows_run(self) || self.detail.is_some() || said
    }
}

/// The text the pane shows: the run's output, else the picked test's time,
/// message and stack, else the panel's message.
fn detail_text(view: &ExplorerView) -> Cow<'_, str> {
    if shows_run(&view.tests) {
        return Cow::Borrowed(&view.tests.output);
    }
    match &view.tests.detail {
        Some(result) => Cow::Owned(format!(
            "{} ms  {}\n{}",
            result.duration.as_millis(),
            result.message.as_deref().unwrap_or_default(),
            result.stack.as_deref().unwrap_or_default()
        )),
        None => Cow::Borrowed(view.tests.message.as_deref().unwrap_or_default()),
    }
}

/// The pane while it is on and has something to show, or a test runs.
pub(crate) fn output_pane(
    view: &mut ExplorerView,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) -> Option<AnyElement> {
    let fonts: Typography = crate::settings::typography(cx);
    let mut pane: OutputPane = std::mem::take(&mut view.tests.pane);
    let focus: FocusHandle = pane.focus.get_or_insert_with(|| cx.focus_handle()).clone();
    let shown: bool = fonts.shown.output && view.tests.has_output();
    if shown {
        pane.set_text(&detail_text(view));
        let room: f32 =
            crate::intel::view::strips::width(view, bb_ui::Pane::Output, window, &fonts);
        fit(&mut pane, (room, &fonts), window, cx);
    }
    view.tests.pane = pane;
    if !shown {
        // The keys never stay with a pane that is gone.
        if focus.is_focused(window) {
            window.focus(&view.editor_focus, cx);
        }
        return None;
    }
    Some(framed(view, &focus, cx))
}

/// The title row, which drags the pane, and the text.
fn framed(view: &ExplorerView, focus: &FocusHandle, cx: &mut Context<ExplorerView>) -> AnyElement {
    let theme: Theme = view.theme;
    div()
        .debug_selector(|| String::from("output-pane"))
        .size_full()
        .flex()
        .flex_col()
        .bg(color(theme.surface))
        .text_color(color(theme.text))
        .child(crate::intel::view::strips::grip(
            title(view, theme, cx),
            bb_ui::Pane::Output,
            &name(view),
            theme,
        ))
        .child(text_box(view, focus, cx).flex_1().min_h(px(0.0)))
        .into_any_element()
}

/// Wrap the text to the pane's width while word wrap is on.
fn fit(
    pane: &mut OutputPane,
    (room, fonts): (f32, &Typography),
    window: &Window,
    cx: &mut gpui::App,
) {
    let width: f32 = (room - 2.0 * mouse::PAD_PX).max(1.0);
    let key: Option<bb_select::WrapKey> = fonts.wrap.then(|| {
        (
            width.to_bits(),
            fonts.family.clone(),
            fonts.size().to_bits(),
        )
    });
    pane.fit(key, |lines: &[String]| {
        crate::editor::wrap::rows_of(lines, width, window, cx)
    });
}

/// The rows in a box that takes the mouse and the keys; only the rows in
/// view are built, so a long output costs no more than a short one.
fn text_box(
    view: &ExplorerView,
    focus: &FocusHandle,
    cx: &mut Context<ExplorerView>,
) -> gpui::Stateful<gpui::Div> {
    let lines: gpui::UniformList = uniform_list(
        "output-rows",
        view.tests.pane.row_count(),
        cx.processor(
            |view: &mut ExplorerView,
             range: std::ops::Range<usize>,
             _: &mut Window,
             cx: &mut Context<ExplorerView>| {
                let theme: Theme = view.theme;
                range
                    .map(|index: usize| rows::row(view, index, theme, cx))
                    .collect::<Vec<AnyElement>>()
            },
        ),
    )
    .track_scroll(&view.tests.pane.scroll)
    .size_full();
    div()
        .id("test-detail")
        .debug_selector(|| String::from("test-detail"))
        .key_context("Output")
        .track_focus(focus)
        .on_key_down(cx.listener(mouse::key))
        .on_mouse_down(gpui::MouseButton::Left, cx.listener(mouse::press))
        .relative()
        .overflow_hidden()
        .cursor_text()
        .child(if view.tests.pane.wraps() {
            lines
        } else {
            lines
                .with_horizontal_sizing_behavior(gpui::ListHorizontalSizingBehavior::Unconstrained)
                .with_width_from_item(view.tests.pane.longest())
        })
        .child(mouse::follow(cx).absolute().size_0())
        .children(crate::editor::panel_bar(
            view,
            crate::editor::PanelBar::Output,
            cx,
        ))
}

/// What the pane shows, for its title and its editor tab.
fn name(view: &ExplorerView) -> String {
    match (&view.tests.detail, shows_run(&view.tests)) {
        (Some(result), false) => format!("{} output", result.fqn.parts().spec),
        _ => String::from("Test output"),
    }
}

/// The title row: what it shows, Open in tab, and Hide.
fn title(view: &ExplorerView, theme: Theme, cx: &mut Context<ExplorerView>) -> gpui::Div {
    let open: gpui::Stateful<gpui::Div> = title_link("test-detail-open-tab", "Open in tab", theme)
        .on_click(cx.listener(
            |view: &mut ExplorerView,
             _: &gpui::ClickEvent,
             _: &mut Window,
             cx: &mut Context<ExplorerView>| {
                open_in_tab(view);
                cx.notify();
            },
        ));
    let hide: gpui::Stateful<gpui::Div> = title_link("output-hide", "Hide", theme).on_click(
        |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
            crate::settings::update_with(cx, |t: &mut Typography| t.shown.output = false);
        },
    );
    crate::intel::view::one_line(crate::intel::view::TITLE_PX)
        .gap_4()
        .px_2()
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_color(color(theme.text_dim))
                .child(name(view)),
        )
        .child(open)
        .child(hide)
}

fn title_link(id: &'static str, label: &'static str, theme: Theme) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .debug_selector(move || String::from(id))
        .flex_none()
        .text_color(color(theme.accent))
        .cursor_pointer()
        .hover(|el: gpui::StyleRefinement| el.underline())
        .child(label)
}

/// TESTS > Output: the run's output or the picked test's result; a pane
/// turned off comes back on with the output.
pub(super) fn toggle_output(view: &mut ExplorerView, cx: &mut Context<ExplorerView>) {
    let on: bool = crate::settings::typography(cx).shown.output;
    view.tests.output_open = !on || !view.tests.output_open;
    if !on {
        crate::settings::update_with(cx, |t: &mut Typography| t.shown.output = true);
    }
    cx.notify();
}

/// Open the pane's text in a read-only editor tab named for the test.
fn open_in_tab(view: &mut ExplorerView) {
    let dir: std::path::PathBuf = view.root.clone();
    let text: String = detail_text(view).into_owned();
    if let Err(error) = view.tabs.open_text(&dir, &name(view), &text) {
        view.report(&error);
    }
}
