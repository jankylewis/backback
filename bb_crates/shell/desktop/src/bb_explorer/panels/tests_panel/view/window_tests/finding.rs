//! BB-FEAT-133: Find in the output pane.

use gpui::{Modifiers, TestAppContext, VisualTestContext};

use super::failure_window;
use super::pane::{set, show, Rig};
use crate::ExplorerView;

fn shown(vcx: &mut VisualTestContext, name: &'static str) -> bool {
    vcx.debug_bounds(name).is_some()
}

fn click(vcx: &mut VisualTestContext, name: &'static str) {
    let at: gpui::Point<gpui::Pixels> = super::pane::bounds(vcx, name).center();
    vcx.simulate_click(at, Modifiers::default());
    vcx.run_until_parked();
}

fn picked(view: &gpui::Entity<ExplorerView>, vcx: &mut VisualTestContext) -> (usize, usize) {
    vcx.run_until_parked();
    view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        let (index, row, column): (usize, crate::editor::wrap::Row, usize) =
            v.tests.pane.selected_row().unwrap();
        let list: gpui::ScrollHandle = v.tests.pane.scroll.0.borrow().base_handle.clone();
        let height: f32 = f32::from(list.bounds().size.height);
        let top: f32 = f32::from(list.offset().y) + f32::from(u16::try_from(index).unwrap()) * 20.0;
        assert!(top > -height && top < height * 2.0, "row {index} near view");
        (row.line, row.start + column)
    })
}

#[gpui::test]
fn find_goes_through_the_matches_of_the_output(cx: &mut TestAppContext) {
    let (_dir, _root, view, vcx): Rig<'_> = failure_window(cx);
    let text: String = format!(
        "é Needle needle\n{}{}needle\n",
        "line\n".repeat(300),
        "wide ".repeat(100)
    );
    show(&view, vcx, text.clone());
    click(vcx, "output-find");
    vcx.simulate_keystrokes("n e e d l e");
    assert_eq!(picked(&view, vcx), (0, 2));
    assert!(shown(vcx, "output-find-count-1-of-3"));
    vcx.simulate_keystrokes("enter enter");
    assert_eq!(picked(&view, vcx), (301, 500));
    assert!(shown(vcx, "output-find-count-3-of-3"));
    let across: f32 = view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        let list: gpui::ScrollHandle = v.tests.pane.scroll.0.borrow().base_handle.clone();
        f32::from(list.offset().x)
    });
    assert!(across < -100.0, "a far match scrolls sideways: {across}");
    vcx.simulate_keystrokes("enter");
    assert_eq!(picked(&view, vcx), (0, 2), "round the end");
    click(vcx, "output-find-previous");
    assert_eq!(picked(&view, vcx), (301, 500));
    set(vcx, |t: &mut bb_ui::Typography| t.wrap = true);
    vcx.simulate_keystrokes("shift-enter");
    assert_eq!(picked(&view, vcx), (0, 9), "wrapped");
    // More output while the test runs: the place stays, the count grows.
    show(&view, vcx, format!("{text}needle\n"));
    assert!(shown(vcx, "output-find-count-2-of-4"));
    vcx.simulate_keystrokes("x");
    vcx.run_until_parked();
    assert!(shown(vcx, "output-find-count-0-of-0"));
}

/// Cmd+F with the keys in the pane finds in the pane, with the selected text
/// asked for; Esc gives the keys back to the text.
#[gpui::test]
fn cmd_f_in_the_pane_finds_there_and_esc_closes_it(cx: &mut TestAppContext) {
    let (_dir, _root, view, vcx): Rig<'_> = failure_window(cx);
    show(&view, vcx, "alpha beta\nbeta\n".to_owned());
    let position: gpui::Point<gpui::Pixels> = super::pane::place(&view, vcx, (0, 7));
    vcx.simulate_event(gpui::MouseDownEvent {
        button: gpui::MouseButton::Left,
        position,
        modifiers: Modifiers::default(),
        click_count: 2,
        first_mouse: false,
    });
    vcx.simulate_mouse_up(position, gpui::MouseButton::Left, Modifiers::default());
    vcx.dispatch_action(crate::quick_open::FindInFile);
    vcx.run_until_parked();
    assert!(shown(vcx, "output-find-count-1-of-2"));
    let box_open: bool = view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        v.quick_open.is_some()
    });
    assert!(!box_open, "not the editor's Find");
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    assert!(!shown(vcx, "output-find-text"));
    vcx.simulate_keystrokes("cmd-a cmd-c");
    let all: Option<String> = vcx
        .read_from_clipboard()
        .and_then(|item: gpui::ClipboardItem| item.text());
    assert_eq!(all.as_deref(), Some("alpha beta\nbeta"));
}
