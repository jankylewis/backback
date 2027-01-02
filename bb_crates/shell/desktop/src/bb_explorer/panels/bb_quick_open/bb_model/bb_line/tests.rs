//! BB-BUG-118: every typed field selects, copies and takes the mouse.

use gpui::{point, px, Bounds, Entity, Modifiers, MouseButton, Pixels, Point};
use gpui::{TestAppContext, VisualTestContext};

use super::step::{step, Move};
use super::TextLine;
use crate::intel::glue::window_tests::bb_rig::{rig, Rig};
use crate::ExplorerView;

fn at(text: &str, caret: usize) -> TextLine {
    let mut line: TextLine = TextLine::from(text.to_owned());
    line.caret_at(caret, false);
    line
}

#[test]
fn a_pasted_text_stays_one_line_and_replaces_the_selection() {
    let mut line: TextLine = at("[x]", 1);
    line.caret_at(2, true);
    line.insert("a\r\nb\nc\n");
    assert_eq!((&*line, line.caret()), ("[a b c]", 6));
}

#[test]
fn arrows_move_by_chars_and_alt_arrows_by_words() {
    let text: &str = "var x = Needle();";
    assert_eq!(step(text, 17, Move::WordLeft), 8);
    assert_eq!(step(text, 8, Move::WordLeft), 4);
    assert_eq!(step(text, 0, Move::WordRight), 3);
    assert_eq!(step(text, 5, Move::WordRight), 14);
    assert_eq!(step(text, 17, Move::End), 17);
    assert_eq!(step("é", 2, Move::Left), 0, "one char, two bytes");
}

#[test]
fn a_double_click_takes_the_word_or_the_one_char() {
    for (byte, wanted) in [(2, "="), (3, "my_é"), (6, "my_é"), (8, "my_é")] {
        let mut line: TextLine = at("x =my_é;", 0);
        line.select_word(byte);
        assert_eq!(line.selected_text(), Some(wanted), "byte {byte}");
    }
}

fn press(vcx: &mut VisualTestContext, line: &mut TextLine, keys: &'static str) {
    for key in keys.split(' ') {
        let mut stroke: gpui::Keystroke = gpui::Keystroke::parse(key).unwrap();
        if stroke.key.chars().count() == 1 && !stroke.modifiers.platform {
            stroke.key_char = Some(stroke.key.clone());
        }
        vcx.update(|_: &mut gpui::Window, cx: &mut gpui::App| line.press(&stroke, cx));
    }
}

fn clip(vcx: &mut VisualTestContext) -> Option<String> {
    vcx.read_from_clipboard()
        .and_then(|item: gpui::ClipboardItem| item.text())
}

#[gpui::test]
fn keys_select_copy_cut_delete_and_undo(cx: &mut TestAppContext) {
    let (_rig, vcx): (Rig, &mut VisualTestContext) = rig(cx, false);
    let mut line: TextLine = at("one two", 7);
    press(vcx, &mut line, "shift-alt-left cmd-c");
    assert_eq!(clip(vcx).as_deref(), Some("two"));
    press(vcx, &mut line, "left");
    assert_eq!(
        (line.caret(), line.selected_text()),
        (4, None),
        "its left edge"
    );
    press(vcx, &mut line, "shift-cmd-right cmd-x");
    assert_eq!(&*line, "one ");
    press(vcx, &mut line, "cmd-v cmd-v");
    assert_eq!(&*line, "one twotwo");
    press(vcx, &mut line, "alt-backspace");
    assert_eq!(&*line, "one ");
    press(vcx, &mut line, "cmd-z");
    assert_eq!(&*line, "one twotwo");
    press(vcx, &mut line, "shift-cmd-z");
    assert_eq!(&*line, "one ");
    press(vcx, &mut line, "cmd-a cmd-c x");
    assert_eq!((&*line, clip(vcx).as_deref()), ("x", Some("one ")));
    press(vcx, &mut line, "cmd-c");
    assert_eq!(clip(vcx).as_deref(), Some("one "), "nothing selected");
    press(vcx, &mut line, "home delete delete backspace");
    assert!(line.is_empty());
}

fn bounds(vcx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    vcx.run_until_parked();
    vcx.debug_bounds(name)
        .unwrap_or_else(|| panic!("no {name}"))
}

fn drag(vcx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
    vcx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    vcx.run_until_parked();
    vcx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    vcx.run_until_parked();
}

/// Drag over all of the field `text` from its right end out of its left
/// side, copy, and give what was copied.
fn drag_and_copy(vcx: &mut VisualTestContext, text: &'static str) -> Option<String> {
    vcx.write_to_clipboard(gpui::ClipboardItem::new_string("-".to_owned()));
    let field: Bounds<Pixels> = bounds(vcx, text);
    let right: Point<Pixels> = point(field.right() - px(1.0), field.center().y);
    let left: Point<Pixels> = point(field.left() - px(30.0), field.center().y + px(40.0));
    drag(vcx, right, left);
    vcx.simulate_keystrokes("cmd-c");
    clip(vcx)
}

fn query(view: &Entity<ExplorerView>, vcx: &mut VisualTestContext) -> String {
    view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        v.quick_open.as_ref().unwrap().query.to_string()
    })
}

/// The headmate's steps: in Find in Files, mark the text, Cmd+C, Cmd+V.
#[gpui::test]
fn the_mouse_marks_the_text_of_every_find_field(cx: &mut TestAppContext) {
    let (rig, vcx): (Rig, &mut VisualTestContext) = rig(cx, false);
    vcx.dispatch_action(crate::quick_open::FindInFiles);
    vcx.simulate_keystrokes("6 9 0 tab c o tab c s");
    assert_eq!(
        drag_and_copy(vcx, "quick-open-text").as_deref(),
        Some("690")
    );
    vcx.simulate_keystrokes("cmd-v cmd-v");
    assert_eq!(query(&rig.view, vcx), "690690", "keys went to the text");
    assert_eq!(drag_and_copy(vcx, "quick-open-in").as_deref(), Some("co"));
    assert_eq!(
        drag_and_copy(vcx, "quick-open-files").as_deref(),
        Some("cs")
    );
}

/// The EXPLORER and TESTS filters: a drag marks, Cmd+X cuts.
#[gpui::test]
fn the_mouse_marks_the_text_of_both_filters(cx: &mut TestAppContext) {
    let (rig, vcx): (Rig, &mut VisualTestContext) = rig(cx, false);
    for (tab, row, text) in [
        ("open-files", "explorer-filter", "explorer-filter-text"),
        ("open-tests", "test-filter", "test-filter-text"),
    ] {
        for name in [tab, row] {
            let at: Point<Pixels> = bounds(vcx, name).center();
            vcx.simulate_click(at, Modifiers::default());
        }
        vcx.simulate_keystrokes("a b c");
        assert_eq!(drag_and_copy(vcx, text).as_deref(), Some("abc"), "{row}");
        vcx.simulate_keystrokes("cmd-x d");
    }
    let left: (String, String) = rig.view.read_with(vcx, |v: &ExplorerView, _: &gpui::App| {
        (v.name_search.text.to_string(), v.tests.filter.to_string())
    });
    assert_eq!(left, ("d".to_owned(), "d".to_owned()));
}

/// A press puts the caret there, in a text that is scrolled too, and the
/// text stays where it is under the mouse.
#[gpui::test]
fn a_press_puts_the_caret_under_the_mouse(cx: &mut TestAppContext) {
    let (rig, vcx): (Rig, &mut VisualTestContext) = rig(cx, false);
    vcx.dispatch_action(crate::quick_open::FindInFiles);
    vcx.write_to_clipboard(gpui::ClipboardItem::new_string("0123456789".repeat(20)));
    vcx.simulate_keystrokes("cmd-v");
    let field: Bounds<Pixels> = bounds(vcx, "quick-open-text");
    vcx.simulate_click(field.center(), Modifiers::default());
    let caret: Bounds<Pixels> = bounds(vcx, "quick-open-caret");
    assert!(
        (caret.left() - field.center().x).abs() < px(8.0),
        "{caret:?} in {field:?}"
    );
    vcx.simulate_keystrokes("x");
    let text: String = query(&rig.view, vcx);
    let place: usize = text.find('x').unwrap();
    assert!(place > 100 && place < 199, "typed at {place}");
    let shift: Modifiers = Modifiers::shift();
    vcx.simulate_click(point(field.right() - px(1.0), field.center().y), shift);
    vcx.simulate_keystrokes("cmd-c");
    // The text grew by one char, so its last one is past the right edge.
    let marked: String = clip(vcx).unwrap();
    let rest: &str = text.get(place + 1..).unwrap();
    assert!(rest.starts_with(&marked), "{marked} of {rest}");
    assert!(rest.len() - marked.len() <= 1, "{marked} of {rest}");
}
