//! Real mouse input for the readback script: a move or a left click at the
//! char the window draws, optionally with Cmd held (BBEOD15).

use gpui::{AsyncWindowContext, MouseMoveEvent, PlatformInput, WeakEntity, Window};

use crate::editor::wrap;
use crate::ExplorerView;

fn keys(cmd: bool) -> gpui::Modifiers {
    if cmd {
        gpui::Modifiers::command()
    } else {
        gpui::Modifiers::default()
    }
}

/// Move the mouse to the middle of char `col` on `line`, as the window draws it.
pub(super) fn hover(
    view: &WeakEntity<ExplorerView>,
    cx: &mut AsyncWindowContext,
    at: (usize, usize),
    cmd: bool,
) {
    let _gone: gpui::Result<()> = cx.update(|window: &mut Window, cx: &mut gpui::App| {
        if let Some(position) = pointer(view, window, cx, at, true) {
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position,
                    pressed_button: None,
                    modifiers: keys(cmd),
                }),
                cx,
            );
        }
    });
}

/// A real left click on the boundary before char `col` on `line`: it
/// focuses the editor and puts the cursor there, as a person's click does.
pub(super) fn click(
    view: &WeakEntity<ExplorerView>,
    cx: &mut AsyncWindowContext,
    at: (usize, usize),
    cmd: bool,
) {
    let _gone: gpui::Result<()> = cx.update(|window: &mut Window, cx: &mut gpui::App| {
        let Some(position): Option<gpui::Point<gpui::Pixels>> =
            pointer(view, window, cx, at, false)
        else {
            return;
        };
        press(window, cx, position, keys(cmd));
    });
}

/// A real right press on char `col` of `line`, as a person opens a menu.
pub(super) fn right_click(
    view: &WeakEntity<ExplorerView>,
    cx: &mut AsyncWindowContext,
    at: (usize, usize),
) {
    let _gone: gpui::Result<()> = cx.update(|window: &mut Window, cx: &mut gpui::App| {
        if let Some(position) = pointer(view, window, cx, at, true) {
            window.dispatch_event(
                PlatformInput::MouseDown(gpui::MouseDownEvent {
                    button: gpui::MouseButton::Right,
                    position,
                    modifiers: keys(false),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
        }
    });
}

/// A real left press at window point (`x`, `y`): anywhere, such as the
/// Explorer or a pane outside a popup (BB-TG-019).
pub(super) fn press_at(cx: &mut AsyncWindowContext, (x, y): (f32, f32)) {
    let _gone: gpui::Result<()> = cx.update(|window: &mut Window, cx: &mut gpui::App| {
        press(
            window,
            cx,
            gpui::point(gpui::px(x), gpui::px(y)),
            keys(false),
        );
    });
}

/// A real left click on `line` near the window's right edge: past the line's
/// last char, where a person clicks to reach the end of a line (BB-BUG-022).
pub(super) fn click_past(
    view: &WeakEntity<ExplorerView>,
    cx: &mut AsyncWindowContext,
    line: usize,
) {
    let _gone: gpui::Result<()> = cx.update(|window: &mut Window, cx: &mut gpui::App| {
        let Some(at): Option<gpui::Point<gpui::Pixels>> =
            pointer(view, window, cx, (line, 0), false)
        else {
            return;
        };
        let position: gpui::Point<gpui::Pixels> =
            gpui::point(window.viewport_size().width - gpui::px(40.0), at.y);
        press(window, cx, position, keys(false));
    });
}

/// A left button down then up at `position`.
fn press(
    window: &mut Window,
    cx: &mut gpui::App,
    position: gpui::Point<gpui::Pixels>,
    modifiers: gpui::Modifiers,
) {
    let button: gpui::MouseButton = gpui::MouseButton::Left;
    window.dispatch_event(
        PlatformInput::MouseDown(gpui::MouseDownEvent {
            button,
            position,
            modifiers,
            click_count: 1,
            first_mouse: false,
        }),
        cx,
    );
    window.dispatch_event(
        PlatformInput::MouseUp(gpui::MouseUpEvent {
            button,
            position,
            modifiers,
            click_count: 1,
        }),
        cx,
    );
}

/// Where char `col` of `line` is drawn: its middle, or the boundary before
/// it, on the screen row that shows it when word wrap is on.
fn pointer(
    view: &WeakEntity<ExplorerView>,
    window: &Window,
    cx: &mut gpui::App,
    (line, col): (usize, usize),
    middle: bool,
) -> Option<gpui::Point<gpui::Pixels>> {
    let view: gpui::Entity<ExplorerView> = view.upgrade()?;
    let (left, top, (row, indent, col), text): (f32, f32, (usize, f32, usize), String) = view
        .read_with(cx, |v: &ExplorerView, _: &gpui::App| {
            let state: std::cell::Ref<'_, gpui::UniformListScrollState> =
                v.tabs.scroll().0.borrow();
            let bounds: gpui::Bounds<gpui::Pixels> = state.base_handle.bounds();
            let (row, part): (usize, wrap::Part) = v.tabs.active_tab().map_or_else(
                || (line, wrap::Part::whole(line)),
                |tab: &crate::editor::Tab| wrap::spot(tab, line, col),
            );
            let text: String = v
                .tabs
                .active_tab()
                .map(|tab: &crate::editor::Tab| wrap::part_text(tab, &part))
                .unwrap_or_default();
            (
                v.editor_left(&crate::settings::typography(cx))
                    + crate::settings::typography(cx).gutter_width(),
                f32::from(bounds.origin.y) + f32::from(state.base_handle.offset().y),
                (row, part.indent, col.saturating_sub(part.columns.start)),
                text,
            )
        });
    let row: f32 = f32::from(u16::try_from(row).unwrap_or(u16::MAX));
    let height: f32 = crate::settings::typography(cx).line_height();
    let columns: crate::editor::Columns =
        crate::editor::Columns::shape(window, &text, &crate::settings::typography(cx));
    let x: f32 = if middle {
        f32::midpoint(columns.x_of(col), columns.x_of(col.saturating_add(1)))
    } else {
        columns.x_of(col)
    };
    Some(gpui::point(
        gpui::px(left + indent + x),
        gpui::px(top + height * row + height / 2.0),
    ))
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, VisualTestContext, Window};

    use crate::editor::wrap::Row;
    use crate::intel::glue::window_tests::bb_rig::{rig_with, Rig};
    use crate::ExplorerView;

    /// BB-TG (2026-12-16): `hover:`/`click:` aim at the row that shows the
    /// char when word wrap is on, not at the line's first row.
    #[gpui::test]
    fn a_click_aimed_at_a_wrapped_char_lands_on_it(cx: &mut TestAppContext) {
        let long: String = format!("class A\n{{\n    // {}\n}}\n", "word ".repeat(120));
        let (rig, vcx): (Rig, &mut VisualTestContext) = rig_with(cx, false, true, &long);
        vcx.update(|_: &mut Window, cx: &mut gpui::App| {
            let mut fonts: bb_ui::Typography = crate::settings::typography(cx);
            fonts.wrap = true;
            crate::settings::apply(cx, fonts);
        });
        vcx.run_until_parked();
        let second: Row = rig.view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
            let tab: &crate::editor::Tab = v.tabs.active_tab().unwrap();
            let (row, _): (usize, crate::editor::wrap::Part) = crate::editor::wrap::spot(tab, 2, 0);
            tab.wrap.as_ref().unwrap().rows.get(row + 1).unwrap()
        });
        assert_eq!(second.line, 2, "the long line wraps");
        let col: usize = second.start + 2;
        let weak: gpui::WeakEntity<ExplorerView> = rig.view.downgrade();
        vcx.update(|window: &mut Window, cx: &mut gpui::App| {
            let at: gpui::Point<gpui::Pixels> =
                super::pointer(&weak, window, cx, (2, col), false).unwrap();
            super::press(window, cx, at, gpui::Modifiers::default());
        });
        vcx.run_until_parked();
        let (line, column): (usize, usize) =
            rig.view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
                let doc: &bb_text::Document = v.tabs.active().unwrap();
                let line: usize = doc.cursor_line();
                (
                    line,
                    doc.cursor().raw() - doc.line_start(line).unwrap().raw(),
                )
            });
        assert_eq!((line, column), (2, col));
    }
}
