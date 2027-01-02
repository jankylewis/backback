//! Find in the output pane (BB-FEAT-133): the query, its matches in lines
//! and char columns, and the one the pane stands on, which is selected.

use super::{OutputPane, Spot};
use crate::editor::wrap::Row;
use crate::quick_open::TextLine;

/// One match: its line and its first and past-the-last column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Hit {
    line: usize,
    from: usize,
    to: usize,
}

/// The open find bar.
#[derive(Default)]
pub(crate) struct PaneFind {
    pub(crate) query: TextLine,
    hits: Vec<Hit>,
    at: usize,
}

impl PaneFind {
    /// The match the pane stands on, from 1, and how many there are.
    pub(crate) fn count(&self) -> (usize, usize) {
        let at: usize = self.at.saturating_add(1);
        (at.min(self.hits.len()), self.hits.len())
    }

    /// Find the query again in `lines`, as Find in File reads it.
    pub(super) fn search(&mut self, lines: &[String]) {
        self.hits.clear();
        if let Ok(query) = bb_search::Query::parse(&self.query) {
            for (line, text) in lines.iter().enumerate() {
                self.hits
                    .extend(query.spans(text).map(|(start, end): (usize, usize)| Hit {
                        line,
                        from: column_of(text, start),
                        to: column_of(text, end),
                    }));
            }
        }
        self.at = self.at.min(self.hits.len().saturating_sub(1));
    }
}

impl OutputPane {
    /// Open the bar: it asks for the text selected on one line, else keeps
    /// its last query, selected so that typing replaces it.
    pub(crate) fn open_find(&mut self) {
        let picked: Option<String> = self
            .selected_text()
            .filter(|text: &String| !text.contains('\n'));
        let find: &mut PaneFind = self.find.get_or_insert_with(PaneFind::default);
        if let Some(text) = picked {
            find.query = TextLine::from(text);
        }
        find.query.select_all();
        self.search();
    }

    /// The query changed: stand on its first match from the selection on.
    pub(crate) fn search(&mut self) {
        let from: Spot = self
            .span()
            .map_or(Spot::default(), |(a, _): (Spot, Spot)| a);
        let Some(find): Option<&mut PaneFind> = self.find.as_mut() else {
            return;
        };
        find.search(&self.lines);
        find.at = find
            .hits
            .iter()
            .position(|hit: &Hit| (hit.line, hit.from) >= (from.line, from.column))
            .unwrap_or(0);
        self.select_hit();
    }

    /// The next or previous match, round the ends.
    pub(crate) fn step_find(&mut self, next: bool) {
        if let Some(find) = self.find.as_mut() {
            let len: usize = find.hits.len().max(1);
            let by: usize = if next { 1 } else { len - 1 };
            find.at = (find.at + by) % len;
        }
        self.select_hit();
    }

    fn select_hit(&mut self) {
        let hit: Option<Hit> = self
            .find
            .as_ref()
            .and_then(|find: &PaneFind| find.hits.get(find.at).copied());
        if let Some(Hit { line, from, to }) = hit {
            self.selection = Some((Spot { line, column: from }, Spot { line, column: to }));
        }
    }

    /// The row the selection starts on, and its first column in that row.
    pub(crate) fn selected_row(&self) -> Option<(usize, Row, usize)> {
        let (from, _): (Spot, Spot) = self.span()?;
        (0..self.row_count())
            .filter_map(|index: usize| Some((index, self.row(index)?)))
            .find(|(_, row): &(usize, Row)| {
                row.line == from.line && (from.column < row.end || row.last)
            })
            .map(|(index, row): (usize, Row)| {
                let column: usize = from.column.saturating_sub(row.start);
                (index, row, column)
            })
    }

    /// The columns of row `row` that match, counted from its first char.
    pub(crate) fn found_in(&self, row: &Row) -> Vec<(usize, usize)> {
        let hits: &[Hit] = self
            .find
            .as_ref()
            .map_or(&[], |find: &PaneFind| find.hits.as_slice());
        let first: usize = hits.partition_point(|hit: &Hit| hit.line < row.line);
        hits.iter()
            .skip(first)
            .take_while(|hit: &&Hit| hit.line == row.line)
            .map(|hit: &Hit| (hit.from.max(row.start), hit.to.min(row.end)))
            .filter(|(from, to): &(usize, usize)| from < to)
            .map(|(from, to): (usize, usize)| (from - row.start, to - row.start))
            .collect()
    }
}

/// The char column of byte `byte` of `text`.
fn column_of(text: &str, byte: usize) -> usize {
    text.get(..byte)
        .map_or(0, |head: &str| head.chars().count())
}
