//! The output pane's mouse and keys (BB-FEAT-128): a drag selects, two
//! clicks take a word, three a line; Cmd+C copies, Cmd+A selects all. A
//! drag may leave the pane: it scrolls to the row the mouse is level with.

use gpui::{App, Bounds, Context, DispatchPhase, KeyDownEvent, MouseDownEvent, MouseMoveEvent};
use gpui::{MouseUpEvent, Pixels, Point, WeakEntity, Window};

use super::bb_select::{OutputPane, Spot};
use crate::ExplorerView;

/// Room left of the text, in points.
pub(super) const PAD_PX: f32 = 8.0;

/// A press takes the keys and starts a selection.
pub(super) fn press(
    view: &mut ExplorerView,
    event: &MouseDownEvent,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    if let Some(focus) = &view.tests.pane.focus {
        window.focus(focus, cx);
    }
    if let Some((_, spot)) = spot_at(&view.tests.pane, event.position, window, cx) {
        view.tests.pane.press(spot, event.click_count);
    }
    cx.notify();
}

/// While the button is down the selection follows the mouse anywhere, out
/// of the window too: a `div` hears no move past its own edge, and the pane
/// is at the window's.
pub(super) fn follow(cx: &Context<ExplorerView>) -> gpui::Canvas<()> {
    let moved: WeakEntity<ExplorerView> = cx.weak_entity();
    let released: WeakEntity<ExplorerView> = moved.clone();
    gpui::canvas(
        |_: Bounds<Pixels>, _: &mut Window, _: &mut App| (),
        move |_: Bounds<Pixels>, (): (), window: &mut Window, _: &mut App| {
            window.on_mouse_event(
                move |event: &MouseMoveEvent,
                      phase: DispatchPhase,
                      window: &mut Window,
                      cx: &mut App| {
                    if phase == DispatchPhase::Capture {
                        let _gone: gpui::Result<()> = moved.update(
                            cx,
                            |view: &mut ExplorerView, cx: &mut Context<ExplorerView>| {
                                drag(view, event, window, cx);
                            },
                        );
                    }
                },
            );
            window.on_mouse_event(
                move |_: &MouseUpEvent, _: DispatchPhase, _: &mut Window, cx: &mut App| {
                    let _gone: gpui::Result<()> = released.update(
                        cx,
                        |view: &mut ExplorerView, _: &mut Context<ExplorerView>| {
                            view.tests.pane.selecting = false;
                        },
                    );
                },
            );
        },
    )
}

fn drag(
    view: &mut ExplorerView,
    event: &MouseMoveEvent,
    window: &Window,
    cx: &mut Context<ExplorerView>,
) {
    if !view.tests.pane.selecting {
        return;
    }
    if !event.dragging() {
        view.tests.pane.selecting = false;
        return;
    }
    if let Some((row, spot)) = spot_at(&view.tests.pane, event.position, window, cx) {
        let pane: &mut OutputPane = &mut view.tests.pane;
        pane.extend(spot);
        // Above or below the pane: bring that row in.
        pane.scroll
            .scroll_to_item(row, gpui::ScrollStrategy::Nearest);
        cx.notify();
    }
}

pub(super) fn key(
    view: &mut ExplorerView,
    event: &KeyDownEvent,
    _: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    if !event.keystroke.modifiers.platform {
        return;
    }
    match event.keystroke.key.as_str() {
        "c" => {
            if let Some(text) = view.tests.pane.selected_text() {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
            }
        }
        "a" => view.tests.pane.select_all(),
        _ => return,
    }
    cx.stop_propagation();
    cx.notify();
}

/// The row and the place in the text at `at`, from last frame's rows and
/// the font; past the last row is the text's end.
fn spot_at(
    pane: &OutputPane,
    at: Point<Pixels>,
    window: &Window,
    cx: &gpui::App,
) -> Option<(usize, Spot)> {
    let fonts: bb_ui::Typography = crate::settings::typography(cx);
    let scroll: gpui::ScrollHandle = pane.scroll.0.borrow().base_handle.clone();
    let from: Point<Pixels> = scroll.bounds().origin + scroll.offset();
    let last: usize = pane.row_count().checked_sub(1)?;
    let wanted: usize = rows_in(f32::from(at.y - from.y), fonts.line_height(), last);
    let index: usize = wanted.min(last);
    let row: crate::editor::wrap::Row = pane.row(index)?;
    let column: usize = if wanted > last {
        row.end
    } else {
        let x: f32 = f32::from(at.x - from.x) - PAD_PX - row.indent;
        crate::editor::Columns::shape(window, &pane.row_text(&row), &fonts)
            .column_at(x)
            .saturating_add(row.start)
    };
    Some((
        index,
        Spot {
            line: row.line,
            column,
        },
    ))
}

/// Whole rows of `height` in `space`, at most one past `last` (no casts).
fn rows_in(space: f32, height: f32, last: usize) -> usize {
    let (mut count, mut left): (usize, f32) = (0, space);
    while left >= height && count <= last {
        count += 1;
        left -= height;
    }
    count
}
