//! The output pane's text (BB-FEAT-128): its lines, the rows they wrap to
//! and the mouse selection, in lines and char columns, so the selection
//! stays on its text when the pane is resized or more output comes.

pub(super) mod bar;
mod bb_find;

pub(crate) use bb_find::PaneFind;
use gpui::{FocusHandle, UniformListScrollHandle};

use crate::editor::wrap::{Row, Rows};

/// A place in the text: a line and the char boundary before `column`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Spot {
    pub(crate) line: usize,
    pub(crate) column: usize,
}

/// What the rows were wrapped for: the width, the font and its size.
pub(crate) type WrapKey = (u32, String, u32);

#[derive(Default)]
pub(crate) struct OutputPane {
    text: String,
    lines: Vec<String>,
    /// The wrapped rows; `None` with word wrap off: a line is a row.
    rows: Option<(WrapKey, Rows)>,
    /// Where the press was and where the mouse is now.
    selection: Option<(Spot, Spot)>,
    /// The button is down: the mouse extends the selection.
    pub(crate) selecting: bool,
    pub(crate) scroll: UniformListScrollHandle,
    /// Made when the pane first draws.
    pub(crate) focus: Option<FocusHandle>,
    /// The open find bar, and its keys' focus (BB-FEAT-133).
    pub(crate) find: Option<PaneFind>,
    pub(crate) find_focus: Option<FocusHandle>,
}

impl OutputPane {
    /// Show `text`; more lines after the shown ones keep the selection.
    pub(crate) fn set_text(&mut self, text: &str) {
        if self.text == text {
            return;
        }
        if !text.starts_with(&self.text) {
            self.selection = None;
        }
        text.clone_into(&mut self.text);
        self.lines = text.lines().map(str::to_owned).collect();
        self.rows = None;
        if let Some(find) = self.find.as_mut() {
            find.search(&self.lines);
        }
    }

    /// Wrap the lines with `wrap` unless they are wrapped for `key`; no key
    /// is word wrap off, and a text as long as a file that does not wrap
    /// scrolls sideways too.
    pub(crate) fn fit(&mut self, key: Option<WrapKey>, wrap: impl FnOnce(&[String]) -> Rows) {
        let key: Option<WrapKey> =
            key.filter(|_: &WrapKey| self.text.len() <= crate::editor::wrap::MAX_CHARS);
        let Some(key): Option<WrapKey> = key else {
            self.rows = None;
            return;
        };
        if self
            .rows
            .as_ref()
            .is_none_or(|(at, _): &(WrapKey, Rows)| *at != key)
        {
            self.rows = Some((key, wrap(&self.lines)));
        }
    }

    /// Whether the rows are wrapped: then none is wider than the window.
    pub(crate) fn wraps(&self) -> bool {
        self.rows.is_some()
    }

    pub(crate) fn row_count(&self) -> usize {
        self.rows
            .as_ref()
            .map_or(self.lines.len(), |(_, rows): &(WrapKey, Rows)| rows.len())
    }

    /// Row `index`: a part of a line, or line `index` whole.
    pub(crate) fn row(&self, index: usize) -> Option<Row> {
        match &self.rows {
            Some((_, rows)) => rows.get(index),
            None => self.lines.get(index).map(|text: &String| Row {
                line: index,
                start: 0,
                end: text.chars().count(),
                indent: 0.0,
                first: true,
                last: true,
            }),
        }
    }

    pub(crate) fn line(&self, line: usize) -> &str {
        self.lines.get(line).map_or("", String::as_str)
    }

    /// The chars row `row` shows.
    pub(crate) fn row_text(&self, row: &Row) -> String {
        chars(self.line(row.line), row.start, row.end)
    }

    /// The longest line, which sets how far the rows scroll across.
    pub(crate) fn longest(&self) -> Option<usize> {
        self.lines
            .iter()
            .enumerate()
            .max_by_key(|(_, text): &(usize, &String)| text.len())
            .map(|(line, _): (usize, &String)| line)
    }

    /// A press at `at`: once starts a selection, twice takes the word, a
    /// third time the line.
    pub(crate) fn press(&mut self, at: Spot, clicks: usize) {
        self.selecting = clicks <= 1;
        let (from, to): (usize, usize) = match clicks {
            0 | 1 => (at.column, at.column),
            2 => word(self.line(at.line), at.column),
            _ => (0, self.line(at.line).chars().count()),
        };
        self.selection = Some((Spot { column: from, ..at }, Spot { column: to, ..at }));
    }

    /// The mouse moved to `at` with the button down.
    pub(crate) fn extend(&mut self, at: Spot) {
        if let Some((_, head)) = self.selection.as_mut() {
            *head = at;
        }
    }

    pub(crate) fn select_all(&mut self) {
        let line: usize = self.lines.len().saturating_sub(1);
        let column: usize = self.line(line).chars().count();
        self.selection = Some((Spot::default(), Spot { line, column }));
    }

    /// The selection's start and end, `None` when it holds nothing.
    fn span(&self) -> Option<(Spot, Spot)> {
        let (a, b): (Spot, Spot) = self.selection?;
        (a != b).then(|| (a.min(b), a.max(b)))
    }

    /// The selected columns of row `row`, counted from its first char.
    pub(crate) fn selected_in(&self, row: &Row) -> Option<(usize, usize)> {
        let (from, to): (Spot, Spot) = self.span()?;
        if row.line < from.line || row.line > to.line {
            return None;
        }
        let first: usize = if row.line == from.line {
            from.column.max(row.start)
        } else {
            row.start
        };
        let end: usize = if row.line == to.line {
            to.column.min(row.end)
        } else {
            row.end
        };
        (first < end).then(|| {
            (
                first.saturating_sub(row.start),
                end.saturating_sub(row.start),
            )
        })
    }

    /// The selected text, lines joined by `\n`; `None` when nothing is.
    pub(crate) fn selected_text(&self) -> Option<String> {
        let (from, to): (Spot, Spot) = self.span()?;
        let parts: Vec<String> = (from.line..=to.line)
            .map(|line: usize| {
                let start: usize = if line == from.line { from.column } else { 0 };
                let end: usize = if line == to.line {
                    to.column
                } else {
                    usize::MAX
                };
                chars(self.line(line), start, end)
            })
            .collect();
        Some(parts.join("\n"))
    }
}

/// Chars `start..end` of `text`.
fn chars(text: &str, start: usize, end: usize) -> String {
    text.chars()
        .skip(start)
        .take(end.saturating_sub(start))
        .collect()
}

/// The word (letters, digits, `_`) around `column`, or the one char there.
fn word(text: &str, column: usize) -> (usize, usize) {
    let all: Vec<char> = text.chars().collect();
    let after: usize = all
        .iter()
        .skip(column)
        .take_while(|c: &&char| in_word(**c))
        .count();
    let before: usize = all
        .iter()
        .take(column)
        .rev()
        .take_while(|c: &&char| in_word(**c))
        .count();
    if before == 0 && after == 0 {
        return (column, column.saturating_add(1).min(all.len()));
    }
    (column.saturating_sub(before), column.saturating_add(after))
}

fn in_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
