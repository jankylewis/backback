use gpui::{TestAppContext, VisualTestContext};

use crate::intel::glue::window_tests::bb_rig::{rig_with, Rig};
use crate::ExplorerView;

fn click(vcx: &mut VisualTestContext, selector: &'static str) {
    let at: gpui::Point<gpui::Pixels> = vcx.debug_bounds(selector).unwrap().center();
    vcx.simulate_click(at, gpui::Modifiers::default());
    vcx.run_until_parked();
}

#[gpui::test]
fn cmd_f_counts_matches_in_the_open_buffer_and_moves_the_selection(cx: &mut TestAppContext) {
    let (rig, vcx): (Rig, &mut VisualTestContext) =
        rig_with(cx, false, true, "needle needle\nneedle needle\n");
    vcx.dispatch_action(super::FindInFile);
    vcx.simulate_keystrokes("n e e d l e");
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("file-find-count-1-of-4").is_some());
    let first: Option<(bb_text::CharIdx, bb_text::CharIdx)> =
        rig.view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
            v.tabs.active_tab().unwrap().document.selection()
        });
    click(vcx, "file-find-next");
    assert!(vcx.debug_bounds("file-find-count-2-of-4").is_some());
    vcx.simulate_keystrokes("left");
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("file-find-count-2-of-4").is_some());
    let second: Option<(bb_text::CharIdx, bb_text::CharIdx)> =
        rig.view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
            v.tabs.active_tab().unwrap().document.selection()
        });
    assert_ne!(first, second);
    click(vcx, "file-find-previous");
    assert!(vcx.debug_bounds("file-find-count-1-of-4").is_some());
}

/// The `selector` box lies inside the `frame` box, left to right.
fn inside(vcx: &mut VisualTestContext, selector: &'static str, frame: &'static str) -> bool {
    let inner: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds(selector).unwrap();
    let outer: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds(frame).unwrap();
    inner.left() >= outer.left() && inner.right() <= outer.right()
}

/// BB-BUG-113: a long query stays in its box, and the caret stays in sight
/// wherever it is, in every box that has a query line.
#[gpui::test]
fn a_long_query_stays_in_its_box_with_the_caret_in_sight(cx: &mut TestAppContext) {
    let (_rig, vcx): (Rig, &mut VisualTestContext) = rig_with(cx, false, true, "x\n");
    let long: String = "Smk_Green_Access_Signin_".repeat(12);
    let boxes: [Box<dyn gpui::Action>; 3] = [
        Box::new(crate::quick_open::FindInFiles),
        Box::new(super::FindInFile),
        Box::new(super::GoToFile),
    ];
    for open in boxes {
        let name: &'static str = open.name();
        vcx.update(|w: &mut gpui::Window, cx: &mut gpui::App| w.dispatch_action(open, cx));
        vcx.run_until_parked();
        vcx.write_to_clipboard(gpui::ClipboardItem::new_string(long.clone()));
        vcx.simulate_keystrokes("cmd-v");
        for keys in ["end", "left left left", "home", "right right right"] {
            vcx.simulate_keystrokes(keys);
            vcx.run_until_parked();
            for part in ["quick-open-before", "quick-open-caret", "quick-open-after"] {
                assert!(
                    inside(vcx, part, "quick-open-query"),
                    "{name}: {part} left the box after {keys}"
                );
            }
            let typed: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("quick-open-typed").unwrap();
            let caret: gpui::Bounds<gpui::Pixels> = vcx.debug_bounds("quick-open-caret").unwrap();
            assert!(
                (typed.right() - caret.left()).abs() <= gpui::px(1.0),
                "{name}: the text beside the caret is hidden after {keys}: {typed:?} {caret:?}"
            );
        }
        if name.ends_with("FindInFile") {
            assert!(
                inside(vcx, "file-find-next", "quick-open-query"),
                "Next was pushed out"
            );
        }
        vcx.simulate_keystrokes("escape");
    }
}
