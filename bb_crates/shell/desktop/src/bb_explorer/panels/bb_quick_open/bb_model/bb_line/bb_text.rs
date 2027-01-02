//! The text, its caret and its selection, and what each key does to them.

use gpui::{App, ClipboardItem, Keystroke};

use super::draw::Look;
use super::step::{step, Move};

/// Edits Cmd+Z can take back.
const UNDO_CAP: usize = 200;

/// The text and the two ends of its selection; the caret is the end that
/// moves. Both are byte offsets on char boundaries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct State {
    text: String,
    caret: usize,
    anchor: usize,
}

/// One line of typed text.
#[derive(Clone, Default)]
pub(crate) struct TextLine {
    now: State,
    undo: Vec<State>,
    redo: Vec<State>,
    /// Where it was last drawn, for the mouse.
    pub(super) look: Look,
}

fn in_word(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

impl PartialEq for TextLine {
    fn eq(&self, other: &TextLine) -> bool {
        self.now == other.now
    }
}

impl Eq for TextLine {}

impl std::fmt::Debug for TextLine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.now.fmt(f)
    }
}

impl std::ops::Deref for TextLine {
    type Target = str;

    fn deref(&self) -> &str {
        &self.now.text
    }
}

/// `text` with the caret after it.
impl From<String> for TextLine {
    fn from(text: String) -> TextLine {
        let end: usize = text.len();
        TextLine {
            now: State {
                text,
                caret: end,
                anchor: end,
            },
            ..TextLine::default()
        }
    }
}

impl TextLine {
    /// `text`, all of it selected: the first key replaces it (BB-BUG-018).
    pub(crate) fn selected(text: String) -> TextLine {
        let mut line: TextLine = TextLine::from(text);
        line.now.anchor = 0;
        line
    }

    pub(crate) fn caret(&self) -> usize {
        self.now.caret
    }

    /// The selection's start and end; the same place twice when empty.
    pub(crate) fn selection(&self) -> (usize, usize) {
        let (a, b): (usize, usize) = (self.now.anchor, self.now.caret);
        (a.min(b), a.max(b))
    }

    /// The selected text, `None` when nothing is.
    pub(crate) fn selected_text(&self) -> Option<&str> {
        let (start, end): (usize, usize) = self.selection();
        self.get(start..end).filter(|t: &&str| !t.is_empty())
    }

    /// Whether all of a text that is not empty is selected.
    pub(crate) fn all_selected(&self) -> bool {
        self.selected_text() == Some(&**self)
    }

    /// Put the caret at byte `at`; with `keep` the selection follows it.
    pub(crate) fn caret_at(&mut self, at: usize, keep: bool) {
        let at: usize = at.min(self.len());
        if self.is_char_boundary(at) {
            self.now.caret = at;
            if !keep {
                self.now.anchor = at;
            }
        }
    }

    pub(crate) fn select_all(&mut self) {
        self.now.anchor = 0;
        self.now.caret = self.len();
    }

    /// Two clicks: the word at byte `at`, or the one char there.
    pub(crate) fn select_word(&mut self, at: usize) {
        let (head, tail): (&str, &str) = self.split_at_checked(at).unwrap_or((self, ""));
        let start: usize = head.trim_end_matches(in_word).len();
        let word: usize = tail.len() - tail.trim_start_matches(in_word).len();
        let end: usize = if start == at && word == 0 {
            step(self, at, Move::Right)
        } else {
            at.saturating_add(word)
        };
        self.now.anchor = start;
        self.now.caret = end;
    }

    /// Put `typed` over the selection or at the caret. A paste keeps one
    /// line: line breaks at its end go, the ones inside become spaces.
    pub(crate) fn insert(&mut self, typed: &str) {
        let line: String = typed
            .trim_end_matches(['\r', '\n'])
            .replace("\r\n", " ")
            .replace(['\r', '\n'], " ");
        let (start, end): (usize, usize) = self.selection();
        self.replace(start, end, &line);
    }

    fn replace(&mut self, start: usize, end: usize, with: &str) {
        if start == end && with.is_empty() {
            return;
        }
        self.undo.push(self.now.clone());
        if self.undo.len() > UNDO_CAP {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.now.text.replace_range(start..end, with);
        self.caret_at(start.saturating_add(with.len()), false);
    }

    /// Backspace or Delete: the selection, else up to where `to` leads.
    fn remove(&mut self, to: Move) {
        let (mut start, mut end): (usize, usize) = self.selection();
        if start == end {
            let other: usize = step(self, start, to);
            (start, end) = (start.min(other), end.max(other));
        }
        self.replace(start, end, "");
    }

    /// Backspace: the selection, else the char before the caret.
    pub(super) fn backspace(&mut self) {
        self.remove(Move::Left);
    }

    /// An arrow key. Without `keep` (Shift), Left and Right leave a selection.
    fn go(&mut self, to: Move, keep: bool) {
        let (start, end): (usize, usize) = self.selection();
        let at: usize = match to {
            Move::Left if !keep && start != end => start,
            Move::Right if !keep && start != end => end,
            Move::Left
            | Move::Right
            | Move::WordLeft
            | Move::WordRight
            | Move::Start
            | Move::End => step(self, self.now.caret, to),
        };
        self.caret_at(at, keep);
    }

    fn undo(&mut self, again: bool) {
        let (from, to): (&mut Vec<State>, &mut Vec<State>) = if again {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(state) = from.pop() {
            to.push(std::mem::replace(&mut self.now, state));
        }
    }

    /// One key press; whether it changed the text.
    pub(crate) fn press(&mut self, stroke: &Keystroke, cx: &mut App) -> bool {
        let before: String = self.now.text.clone();
        let shift: bool = stroke.modifiers.shift;
        let (platform, alt): (bool, bool) = (stroke.modifiers.platform, stroke.modifiers.alt);
        match (stroke.key.as_str(), platform, alt) {
            ("left", true, _) | ("home", _, _) => self.go(Move::Start, shift),
            ("right", true, _) | ("end", _, _) => self.go(Move::End, shift),
            ("left", false, true) => self.go(Move::WordLeft, shift),
            ("right", false, true) => self.go(Move::WordRight, shift),
            ("left", false, false) => self.go(Move::Left, shift),
            ("right", false, false) => self.go(Move::Right, shift),
            ("backspace", true, _) => self.remove(Move::Start),
            ("backspace", false, true) => self.remove(Move::WordLeft),
            ("backspace", false, false) => self.backspace(),
            ("delete", true, _) => self.remove(Move::End),
            ("delete", false, true) => self.remove(Move::WordRight),
            ("delete", false, false) => self.remove(Move::Right),
            (key, true, _) => self.command(key, shift, cx),
            (_, false, _) => {
                let typed: Option<&str> = stroke.key_char.as_deref();
                if let Some(text) = typed.filter(|_: &&str| !stroke.modifiers.control) {
                    self.insert(text);
                }
            }
        }
        before != self.now.text
    }

    /// Cmd+A, C, X, V, Z and Shift+Cmd+Z.
    fn command(&mut self, key: &str, shift: bool, cx: &mut App) {
        match key {
            "a" => self.select_all(),
            "z" => self.undo(shift),
            "c" | "x" => {
                let Some(text): Option<String> = self.selected_text().map(str::to_owned) else {
                    return;
                };
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                if key == "x" {
                    self.insert("");
                }
            }
            "v" => {
                let text: Option<String> = cx
                    .read_from_clipboard()
                    .and_then(|item: ClipboardItem| item.text());
                if let Some(text) = text {
                    self.insert(&text);
                }
            }
            _ => {}
        }
    }
}
