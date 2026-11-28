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
