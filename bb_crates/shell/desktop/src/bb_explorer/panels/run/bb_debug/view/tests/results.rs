//! BB-BUG-115: results asked for while debugging show; Debug covered them.

use bb_intel::{DocPath, DocUri, Location, Span};
use bb_text::LspPoint;
use gpui::{TestAppContext, VisualTestContext};

use crate::intel::bb_worker::protocol::{Answer, Ask, Place, Ticket};
use crate::intel::glue::window_tests::bb_rig::{rig, Rig};
use crate::run::bb_debug::session::{control, Note};
use crate::run::bb_debug::view::notes;
use crate::ExplorerView;

fn change(rig: &Rig, vcx: &mut VisualTestContext, change: impl FnOnce(&mut ExplorerView)) {
    rig.view.update_in(
        vcx,
        |v: &mut ExplorerView, _: &mut gpui::Window, cx: &mut gpui::Context<ExplorerView>| {
            change(v);
            cx.notify();
        },
    );
    vcx.run_until_parked();
}

fn pause(rig: &Rig, vcx: &mut VisualTestContext) {
    change(rig, vcx, |v: &mut ExplorerView| {
        drop(control::fake_paused(v, Vec::new(), None));
    });
    stop_again(rig, vcx);
    assert_eq!(shown(vcx), (true, false));
}

/// The program pauses after a step.
fn stop_again(rig: &Rig, vcx: &mut VisualTestContext) {
    let note: Note = Note::Stopped {
        reason: String::from("step"),
        exception: None,
        frames: Vec::new(),
        vars: Vec::new(),
    };
    rig.view.update_in(
        vcx,
        |v: &mut ExplorerView, w: &mut gpui::Window, cx: &mut gpui::Context<ExplorerView>| {
            notes::apply(v, note, w, cx);
            cx.notify();
        },
    );
    vcx.run_until_parked();
}

/// (Debug is drawn, results are drawn).
fn shown(vcx: &mut VisualTestContext) -> (bool, bool) {
    (
        vcx.debug_bounds("debug-panel").is_some(),
        vcx.debug_bounds("intel-panel").is_some(),
    )
}

fn click(vcx: &mut VisualTestContext, selector: &'static str) {
    let at: gpui::Point<gpui::Pixels> = vcx.debug_bounds(selector).unwrap().center();
    vcx.simulate_click(at, gpui::Modifiers::default());
    vcx.run_until_parked();
}

fn find_usages(rig: &mut Rig, vcx: &mut VisualTestContext) {
    vcx.simulate_keystrokes("shift-f12");
    let (ticket, ask): (Ticket, Ask) = rig.last_ask();
    assert!(matches!(ask, Ask::References(_)));
    let place: Place = Place {
        location: Location {
            uri: DocUri::File(DocPath::new(rig.file.clone()).unwrap()),
            span: Span {
                start: LspPoint {
                    line: 0,
                    character: 6,
                },
                end: LspPoint {
                    line: 0,
                    character: 7,
                },
            },
        },
        preview: String::from("class A"),
    };
    rig.reply(vcx, ticket, Answer::References(vec![place]));
}

#[gpui::test]
fn find_usages_shows_its_results_while_debugging(cx: &mut TestAppContext) {
    let (mut rig, vcx): (Rig, &mut VisualTestContext) = rig(cx, false);
    pause(&rig, vcx);
    find_usages(&mut rig, vcx);
    assert_eq!(shown(vcx), (false, true), "the usages are in front");
    assert!(vcx.debug_bounds("place-0").is_some());
    click(vcx, "show-debug");
    assert_eq!(shown(vcx), (true, false), "Debug is one click away");
    click(vcx, "show-results");
    assert_eq!(shown(vcx), (false, true), "and so are the usages");
    vcx.simulate_keystrokes("escape");
    assert_eq!(shown(vcx), (true, false), "closed: Debug is back");
}

#[gpui::test]
fn problems_show_while_debugging_and_over_older_usages(cx: &mut TestAppContext) {
    let (mut rig, vcx): (Rig, &mut VisualTestContext) = rig(cx, false);
    find_usages(&mut rig, vcx);
    pause(&rig, vcx);
    vcx.simulate_keystrokes("cmd-shift-m");
    assert_eq!(shown(vcx), (false, true));
    assert!(vcx.debug_bounds("place-0").is_none(), "not the old usages");
    vcx.simulate_keystrokes("cmd-shift-m");
    assert_eq!(shown(vcx), (true, false), "the same key closes it");
}

#[gpui::test]
fn the_next_pause_brings_debug_back_but_never_over_a_rename(cx: &mut TestAppContext) {
    let (mut rig, vcx): (Rig, &mut VisualTestContext) = rig(cx, false);
    pause(&rig, vcx);
    find_usages(&mut rig, vcx);
    stop_again(&rig, vcx);
    assert_eq!(shown(vcx), (true, false));
    change(&rig, vcx, |v: &mut ExplorerView| {
        v.intel.rename_preview = Some(crate::intel::model::popups::RenamePreview {
            name: String::from("B"),
            changes: Vec::new(),
            revisions: std::collections::BTreeMap::default(),
        });
    });
    stop_again(&rig, vcx);
    assert_eq!(shown(vcx), (false, true), "Enter would apply it: it shows");
}
