use std::path::PathBuf;

use bb_text::{CharIdx, Document};

use super::QuickOpen;

pub(crate) mod bb_rank;

pub(crate) struct FileFind {
    pub(crate) path: PathBuf,
    hits: Vec<(CharIdx, CharIdx)>,
    selected: usize,
}

impl FileFind {
    pub(crate) fn new(path: PathBuf) -> Self {
        Self {
            path,
            hits: Vec::new(),
            selected: 0,
        }
    }

    pub(crate) fn refresh(&mut self, query: &str, document: &Document) {
        self.hits.clear();
        self.selected = 0;
        let Ok(parsed): Result<bb_search::Query, bb_search::SearchError> =
            bb_search::Query::parse(query)
        else {
            return;
        };
        let text: String = document.text();
        self.hits = parsed
            .spans(&text)
            .map(|(start, end): (usize, usize)| {
                (
                    CharIdx::new(document.rope().byte_to_char(start)),
                    CharIdx::new(document.rope().byte_to_char(end)),
                )
            })
            .collect();
    }

    pub(crate) fn count(&self) -> (usize, usize) {
        (
            if self.hits.is_empty() {
                0
            } else {
                self.selected + 1
            },
            self.hits.len(),
        )
    }

    pub(crate) fn current(&self) -> Option<(CharIdx, CharIdx)> {
        self.hits.get(self.selected).copied()
    }

    pub(crate) fn step(&mut self, next: bool) {
        let len: usize = self.hits.len();
        if len > 0 {
            self.selected = if next {
                (self.selected + 1) % len
            } else {
                (self.selected + len - 1) % len
            };
        }
    }
}

impl QuickOpen {
    pub(crate) fn file_find(&self) -> Option<&FileFind> {
        self.file_find.as_ref()
    }

    pub(crate) fn file_find_mut(&mut self) -> Option<&mut FileFind> {
        self.file_find.as_mut()
    }

    pub(crate) fn file_box(path: PathBuf) -> QuickOpen {
        QuickOpen {
            file_find: Some(FileFind::new(path)),
            ..QuickOpen::blank()
        }
    }
}
