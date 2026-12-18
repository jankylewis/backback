//! The C# items of the editor's right-click menu (BB-FEAT-125): each asks
//! code intelligence about the symbol under the caret, as its key does.

use std::path::Path;

use crate::intel::bb_worker::protocol::Ask;
use crate::ExplorerView;

/// One code item: its selector key, its label with its key, what it asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CodePick {
    Usages,
    Definition,
    Implementation,
    Rename,
}

/// The items in menu order.
pub(crate) const PICKS: [CodePick; 4] = [
    CodePick::Usages,
    CodePick::Definition,
    CodePick::Implementation,
    CodePick::Rename,
];

impl CodePick {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Usages => "usages",
            Self::Definition => "definition",
            Self::Implementation => "implementation",
            Self::Rename => "rename",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Usages => "Find Usages   ⇧F12",
            Self::Definition => "Go to Definition   F12",
            Self::Implementation => "Go to Implementation   ⌥⌘B",
            Self::Rename => "Rename…   F2",
        }
    }

    /// Ask about the symbol under the caret, as the item's key does.
    pub(crate) fn act(self, view: &mut ExplorerView) {
        let ask: fn(bb_text::LspPoint) -> Ask = match self {
            Self::Usages => Ask::References,
            Self::Definition => Ask::Definition,
            Self::Implementation => Ask::Implementation,
            Self::Rename => {
                crate::intel::glue::input::asks::rename_start(view);
                return;
            }
        };
        crate::intel::glue::ask_at_cursor(view, ask, None);
    }
}

/// Whether the code items show for `path`: a C# source file.
pub(crate) fn serves(path: &Path) -> bool {
    crate::intel::glue::route::serves(path)
}
