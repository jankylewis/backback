//! BB-BUG-110: the output pane's text selects with the mouse and copies;
//! long lines follow word wrap.

use bb_ui::Typography;
use gpui::{Bounds, Entity, Modifiers, MouseButton, Pixels, Point, TestAppContext};
use gpui::{VisualTestContext, Window};

use super::failure_window;
use crate::ExplorerView;

pub(super) type Rig<'a> = (
    tempfile::TempDir,
    std::path::PathBuf,
    Entity<ExplorerView>,
    &'a mut VisualTestContext,
);

pub(super) fn set(vcx: &mut VisualTestContext, change: impl FnOnce(&mut Typography)) {
    vcx.update(|_: &mut Window, cx: &mut gpui::App| {
        let mut fonts: Typography = crate::settings::typography(cx);
        change(&mut fonts);
        crate::settings::apply(cx, fonts);
    });
    vcx.run_until_parked();
}

pub(super) fn bounds(vcx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    vcx.debug_bounds(name)
        .unwrap_or_else(|| panic!("no {name}"))
}

/// The window point at the boundary before char `column` of row `row`.
pub(super) fn place(
    view: &Entity<ExplorerView>,
    vcx: &mut VisualTestContext,
    (row, column): (usize, usize),
) -> Point<Pixels> {
    let view: Entity<ExplorerView> = view.clone();
    vcx.update(|window: &mut Window, cx: &mut gpui::App| {
        let fonts: Typography = crate::settings::typography(cx);
        let pane: &crate::tests_panel::OutputPane = &view.read(cx).tests.pane;
        let list: gpui::ScrollHandle = pane.scroll.0.borrow().base_handle.clone();
        let at: crate::editor::wrap::Row = pane.row(row).unwrap();
        let x: f32 = crate::editor::Columns::shape(window, &pane.row_text(&at), &fonts)
            .x_of(column)
            + at.indent
            + 8.0;
        let y: f32 = fonts.line_height() * (f32::from(u16::try_from(row).unwrap()) + 0.5);
        list.bounds().origin + list.offset() + gpui::point(gpui::px(x), gpui::px(y))
    })
}

fn drag(vcx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
    vcx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    vcx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    vcx.run_until_parked();
}

fn selected(view: &Entity<ExplorerView>, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        v.tests.pane.selected_text()
    })
}

fn copied(vcx: &mut VisualTestContext, keys: &str) -> Option<String> {
    vcx.simulate_keystrokes(keys);
    vcx.read_from_clipboard()
        .and_then(|item: gpui::ClipboardItem| item.text())
}

#[gpui::test]
fn a_drag_selects_the_text_and_cmd_c_copies_it(cx: &mut TestAppContext) {
    let (_dir, root, view, vcx): Rig<'_> = failure_window(cx);
    let (from, to): (Point<Pixels>, Point<Pixels>) =
        (place(&view, vcx, (0, 6)), place(&view, vcx, (1, 17)));
    drag(vcx, from, to);
    let wanted: &str = "Expected 3 but was 2\n   at T.S.Fails()";
    assert_eq!(selected(&view, vcx).as_deref(), Some(wanted));
    assert_eq!(copied(vcx, "cmd-c").as_deref(), Some(wanted));
    drag(vcx, to, from);
    assert_eq!(selected(&view, vcx).as_deref(), Some(wanted), "backwards");
    let (from, to): (Point<Pixels>, Point<Pixels>) =
        (place(&view, vcx, (1, 6)), place(&view, vcx, (1, 17)));
    drag(vcx, from, to);
    assert_eq!(
        selected(&view, vcx).as_deref(),
        Some("T.S.Fails()"),
        "a link"
    );
    let all: String = copied(vcx, "cmd-a cmd-c").unwrap();
    assert!(all.starts_with("0 ms  Expected 3 but was 2\n"), "{all}");
    assert!(all.ends_with("in /nowhere/C.cs:line 3"), "{all}");
    let opened: usize = view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| v.tabs.items().len());
    assert_eq!(opened, 0, "selecting over a stack frame opens no file");
    // A click selects nothing: the frame under it opens.
    let link: Point<Pixels> = place(&view, vcx, (1, 5));
    vcx.simulate_click(link, Modifiers::default());
    super::wait_for(&view, vcx, |v: &ExplorerView| !v.tabs.items().is_empty());
    assert_eq!(super::at(&view, vcx), (root.join("A.cs"), 0));
    assert_eq!(selected(&view, vcx), None);
}

#[gpui::test]
fn two_clicks_take_a_word_and_three_the_line(cx: &mut TestAppContext) {
    let (_dir, _root, view, vcx): Rig<'_> = failure_window(cx);
    for (clicks, wanted) in [(2, "Expected"), (3, "0 ms  Expected 3 but was 2")] {
        let position: Point<Pixels> = place(&view, vcx, (0, 9));
        vcx.simulate_event(gpui::MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count: clicks,
            first_mouse: false,
        });
        vcx.simulate_mouse_up(position, MouseButton::Left, Modifiers::default());
        assert_eq!(selected(&view, vcx).as_deref(), Some(wanted));
    }
}

/// Word wrap on: a long line takes more rows, nothing scrolls sideways, and
/// a selection over a wrap copies the line as it is.
#[gpui::test]
fn long_lines_wrap_with_word_wrap_on_and_copy_whole(cx: &mut TestAppContext) {
    let (_dir, _root, view, vcx): Rig<'_> = failure_window(cx);
    let long: String = format!("{}end", "word ".repeat(200));
    show(&view, vcx, long.clone());
    set(vcx, |t: &mut Typography| t.wrap = true);
    let (rows, across): (usize, f32) = view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        let list: gpui::ScrollHandle = v.tests.pane.scroll.0.borrow().base_handle.clone();
        (v.tests.pane.row_count(), f32::from(list.max_offset().x))
    });
    assert!(rows > 1 && across < 1.0, "rows {rows}, across {across}");
    let from: Point<Pixels> = place(&view, vcx, (0, 0));
    let below: Point<Pixels> = bounds(vcx, "test-detail").bottom_right();
    drag(
        vcx,
        from,
        below + gpui::point(gpui::px(0.0), gpui::px(400.0)),
    );
    assert_eq!(selected(&view, vcx), Some(long));
}

pub(super) fn show(view: &Entity<ExplorerView>, vcx: &mut VisualTestContext, text: String) {
    view.update(
        vcx,
        |v: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
            (v.tests.output, v.tests.output_open) = (text, true);
            cx.notify();
        },
    );
    vcx.run_until_parked();
}

/// More output while a test runs keeps the selection and its place.
#[gpui::test]
fn new_output_keeps_the_selection_and_other_text_drops_it(cx: &mut TestAppContext) {
    let (_dir, _root, view, vcx): Rig<'_> = failure_window(cx);
    show(&view, vcx, "first line\n".to_owned());
    let (from, to): (Point<Pixels>, Point<Pixels>) =
        (place(&view, vcx, (0, 0)), place(&view, vcx, (0, 5)));
    drag(vcx, from, to);
    show(
        &view,
        vcx,
        format!("first line\n{}", "more\n".repeat(5_000)),
    );
    assert_eq!(selected(&view, vcx).as_deref(), Some("first"));
    show(&view, vcx, "another run\n".to_owned());
    assert_eq!(selected(&view, vcx), None);
}
