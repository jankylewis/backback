//! The output pane's top rows: its title with Find, Open in tab and Hide,
//! and the find bar (BB-FEAT-133): Cmd+F or Find opens it, Enter and
//! Shift+Enter go through the matches, Esc closes it.

use bb_ui::{bb_theme::Theme, Typography};
use gpui::{div, prelude::*, px, ClickEvent, Context, FocusHandle, KeyDownEvent, Window};

use super::super::{mouse::PAD_PX, name, open_in_tab};
use super::{OutputPane, PaneFind};
use crate::quick_open::{draw, FindInFile, Names, TextLine};
use crate::{color, ExplorerView};

/// The title row: what it shows, Find, Open in tab, and Hide.
pub(in super::super) fn title(
    view: &ExplorerView,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> gpui::Div {
    let find: gpui::Stateful<gpui::Div> = link("output-find", "Find", theme).on_click(cx.listener(
        |view: &mut ExplorerView,
         _: &ClickEvent,
         window: &mut Window,
         cx: &mut Context<ExplorerView>| {
            open(view, &FindInFile, window, cx);
        },
    ));
    let tab: gpui::Stateful<gpui::Div> = link("test-detail-open-tab", "Open in tab", theme)
        .on_click(cx.listener(
            |view: &mut ExplorerView,
             _: &ClickEvent,
             _: &mut Window,
             cx: &mut Context<ExplorerView>| {
                open_in_tab(view);
                cx.notify();
            },
        ));
    let hide: gpui::Stateful<gpui::Div> = link("output-hide", "Hide", theme).on_click(
        |_: &ClickEvent, _: &mut Window, cx: &mut gpui::App| {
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
        .children([find, tab, hide])
}

fn link(id: &'static str, label: &'static str, theme: Theme) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .debug_selector(move || String::from(id))
        .flex_none()
        .text_color(color(theme.accent))
        .cursor_pointer()
        .hover(|el: gpui::StyleRefinement| el.underline())
        .child(label)
}

/// Cmd+F in the pane, or its Find link.
pub(in super::super) fn open(
    view: &mut ExplorerView,
    _: &FindInFile,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    view.tests.pane.open_find();
    let focus: FocusHandle = view
        .tests
        .pane
        .find_focus
        .get_or_insert_with(|| cx.focus_handle())
        .clone();
    window.focus(&focus, cx);
    reveal(&view.tests.pane, window, cx);
    cx.notify();
}

fn close(view: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>) {
    view.tests.pane.find = None;
    if let Some(focus) = &view.tests.pane.focus {
        window.focus(focus, cx);
    }
    cx.notify();
}

fn step(view: &mut ExplorerView, next: bool, window: &Window, cx: &mut Context<ExplorerView>) {
    view.tests.pane.step_find(next);
    reveal(&view.tests.pane, window, cx);
    cx.notify();
}

fn key(
    view: &mut ExplorerView,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    cx.stop_propagation();
    match event.keystroke.key.as_str() {
        "escape" => close(view, window, cx),
        "enter" => step(view, !event.keystroke.modifiers.shift, window, cx),
        _ => {
            let changed: bool =
                pick(view).is_some_and(|query: &mut TextLine| query.press(&event.keystroke, cx));
            if changed {
                view.tests.pane.search();
                reveal(&view.tests.pane, window, cx);
            }
            cx.notify();
        }
    }
}

fn pick(view: &mut ExplorerView) -> Option<&mut TextLine> {
    let find: &mut PaneFind = view.tests.pane.find.as_mut()?;
    Some(&mut find.query)
}

/// Scroll the match the pane stands on into view, sideways too.
fn reveal(pane: &OutputPane, window: &Window, cx: &gpui::App) {
    let Some((index, row, column)): Option<(usize, crate::editor::wrap::Row, usize)> =
        pane.selected_row()
    else {
        return;
    };
    pane.scroll
        .scroll_to_item(index, gpui::ScrollStrategy::Center);
    if pane.wraps() {
        return;
    }
    let fonts: Typography = crate::settings::typography(cx);
    let x: f32 =
        crate::editor::Columns::shape(window, &pane.row_text(&row), &fonts).x_of(column) + PAD_PX;
    let list: gpui::ScrollHandle = pane.scroll.0.borrow().base_handle.clone();
    let (width, mut offset): (f32, gpui::Point<gpui::Pixels>) =
        (f32::from(list.bounds().size.width), list.offset());
    let left: f32 = -f32::from(offset.x);
    if x < left || x > left + width * 0.8 {
        offset.x = px(-(x - width * 0.3).max(0.0));
        list.set_offset(offset);
    }
}

/// Previous or Next.
fn go(
    (id, label): (&'static str, &'static str),
    next: bool,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> gpui::Stateful<gpui::Div> {
    link(id, label, theme).on_click(cx.listener(
        move |view: &mut ExplorerView,
              _: &ClickEvent,
              window: &mut Window,
              cx: &mut Context<ExplorerView>| step(view, next, window, cx),
    ))
}

/// The find bar, while it is open.
pub(in super::super) fn bar(
    view: &ExplorerView,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> Option<gpui::Div> {
    let pane: &OutputPane = &view.tests.pane;
    let (find, focus): (&PaneFind, &FocusHandle) = (pane.find.as_ref()?, pane.find_focus.as_ref()?);
    let (at, total): (usize, usize) = find.count();
    let names: Names = Names {
        text: "output-find-text",
        caret: "output-find-caret",
        hint: "text in this output",
    };
    Some(
        div()
            .track_focus(focus)
            .on_key_down(cx.listener(key))
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .px_2()
            .py(px(2.0))
            .bg(color(theme.overlay))
            .child(div().flex_none().child("Find:"))
            .child(draw(&find.query, names, true, pick, (theme, cx)))
            .child(
                div()
                    .flex_none()
                    .debug_selector(move || format!("output-find-count-{at}-of-{total}"))
                    .child(format!("{at}/{total}")),
            )
            .child(go(("output-find-previous", "Previous"), false, theme, cx))
            .child(go(("output-find-next", "Next"), true, theme, cx))
            .child(crate::intel::view::close_x(
                "output-find-close",
                theme,
                cx,
                close,
            )),
    )
}
