//! Code intelligence state of the window, kept apart from GPUI so every
//! rule here is tested without a window or a server.

mod bb_accept;
pub(crate) mod popups;
pub(crate) mod shown;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::time::Duration;

use bb_intel::{Diagnostic, DocVersion, Severity};

#[cfg(test)]
pub(crate) use bb_accept::{fits, freshness, Freshness};
pub(crate) use bb_accept::{InFlight, Now, Pending, Question};
use popups::{ActionsPopup, CompletionPopup, HoverPopup, PlacesPanel, RenameInput, RenamePreview};
use shown::Diags;
pub(crate) use shown::{LoadStatus, Sent};

/// One answered question's stage times, for the latency budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TraceRow {
    /// In the queue before the server thread took it.
    pub(crate) queued: Duration,
    /// The server's own time.
    pub(crate) server: Duration,
    /// From the server's answer to the UI applying it.
    pub(crate) hop: Duration,
    /// UI frames between applying it and drawing it (0 = the next frame).
    pub(crate) frames: u64,
    /// From the server's answer to the frame that drew it.
    pub(crate) to_paint: Duration,
}

/// A cursor move waiting for its tab to finish opening.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Jump {
    /// The file.
    pub(crate) path: PathBuf,
    /// Where the cursor goes.
    pub(crate) at: bb_text::LspPoint,
    /// Open it read-only (outside the workspace, such as decompiled metadata).
    pub(crate) read_only: bool,
}

/// A completion answer applied but not yet drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Undrawn {
    pub(crate) stages: crate::intel::bb_worker::protocol::Stages,
    /// When the UI applied it.
    pub(crate) applied: std::time::Instant,
    /// The last frame drawn before it was applied.
    pub(crate) frame: u64,
}

/// Everything the window shows about code intelligence.
#[derive(Debug)]
pub(crate) struct IntelModel {
    /// The load.
    pub(crate) status: LoadStatus,
    /// Counts started servers; a stopped one's late events are dropped.
    pub(crate) server: u64,
    /// Projects Roslyn reported it could not load.
    pub(crate) failed_projects: Vec<PathBuf>,
    /// Questions in flight.
    pub(crate) in_flight: InFlight,
    diagnostics: Diags,
    /// The completion list.
    pub(crate) completion: Option<CompletionPopup>,
    /// The hover text.
    pub(crate) hover: Option<HoverPopup>,
    /// The code actions list.
    pub(crate) actions: Option<ActionsPopup>,
    /// The references panel (also Build and Find in Files results).
    pub(crate) references: Option<PlacesPanel>,
    /// Stops the running Find in Files search when a new one starts.
    pub(crate) find_stop: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    /// Cmd + hover: the symbol under the mouse, a link once confirmed.
    pub(crate) link: Option<popups::LinkTarget>,
    /// The F2 box.
    pub(crate) rename_input: Option<RenameInput>,
    /// The rename plan awaiting Apply.
    pub(crate) rename_preview: Option<RenamePreview>,
    /// Whether the Problems panel is open, and which open one is in front.
    pub(crate) problems_open: bool,
    pub(crate) front: popups::Front,
    /// The panel's row list, scrolled both ways (BB-BUG-044).
    pub(crate) rows_scroll: gpui::ScrollHandle,
    /// UI frames drawn so far.
    pub(crate) frame: u64,
    /// Completion latency rows, newest last.
    pub(crate) trace: Vec<TraceRow>,
    /// The completion answer waiting for its first frame.
    pub(crate) undrawn: Option<Undrawn>,
    /// A definition jump waiting for its tab.
    pub(crate) jump: Option<Jump>,
    /// The char the mouse rests on, with a token per move.
    pub(crate) hover_target: Option<(PathBuf, bb_text::CharIdx, u64)>,
    /// The new name of the rename in flight.
    pub(crate) rename_asked: Option<String>,
    /// Window position of the mouse when hover was asked.
    pub(crate) hover_at: (f32, f32),
}

impl IntelModel {
    pub(crate) fn new(status: LoadStatus) -> Self {
        Self {
            status,
            server: 0,
            failed_projects: Vec::new(),
            in_flight: InFlight::default(),
            diagnostics: Diags::default(),
            completion: None,
            hover: None,
            actions: None,
            references: None,
            find_stop: None,
            rename_input: None,
            link: None,
            rename_preview: None,
            problems_open: false,
            front: popups::Front::default(),
            rows_scroll: gpui::ScrollHandle::new(),
            frame: 0,
            trace: Vec::new(),
            undrawn: None,
            jump: None,
            hover_target: None,
            rename_asked: None,
            hover_at: (0.0, 0.0),
        }
    }

    /// The server is gone (`status` says how): fail all questions and drop
    /// every answer it gave, squiggles and Problems included.
    pub(crate) fn server_gone(&mut self, status: LoadStatus) {
        self.status = status;
        self.in_flight.clear();
        self.dismiss();
        self.diagnostics.clear();
        self.references = None;
        self.jump = None;
        self.undrawn = None;
        self.rename_asked = None;
    }

    /// The window sent a request; a sync step moves the server's version.
    pub(crate) fn sent(&mut self, sent: Option<Sent>) {
        let Some(sent): Option<Sent> = sent else {
            return;
        };
        self.diagnostics.sent(sent);
    }

    /// The server version of the text the tab of `path` shows.
    pub(crate) fn shown_version(&self, path: &Path) -> Option<DocVersion> {
        self.diagnostics.shown(path)
    }

    /// Keep the diagnostics of one document unless newer ones are kept.
    pub(crate) fn set_diagnostics(
        &mut self,
        path: PathBuf,
        version: DocVersion,
        list: Vec<Diagnostic>,
    ) {
        let _kept: bool = self.diagnostics.set(path, version, list);
    }

    /// The diagnostics of one document, for the version its tab shows.
    pub(crate) fn diagnostics_of(&self, path: &Path) -> &[Diagnostic] {
        self.diagnostics.of(path)
    }

    /// Every diagnostic, by path, then line, then worst first.
    pub(crate) fn problems(&self) -> Vec<(&Path, &Diagnostic)> {
        let mut all: Vec<(&Path, &Diagnostic)> = self
            .diagnostics
            .all()
            .flat_map(|(path, list): (&Path, &[Diagnostic])| {
                list.iter().map(move |d: &Diagnostic| (path, d))
            })
            .collect();
        all.sort_by_key(|(path, d): &(&Path, &Diagnostic)| {
            (
                *path,
                d.span.start.line,
                rank(d.severity),
                d.span.start.character,
            )
        });
        all
    }

    /// The problems of files inside `root`; decompiled metadata and other
    /// files outside it keep their squiggles but stay out of the list.
    pub(crate) fn problems_in(&self, root: &Path) -> Vec<(&Path, &Diagnostic)> {
        let mut inside: Vec<(&Path, &Diagnostic)> = self.problems();
        inside.retain(|(path, _): &(&Path, &Diagnostic)| path.starts_with(root));
        inside
    }

    /// A tab closed: drop what belongs to it.
    pub(crate) fn closed(&mut self, path: &Path) {
        self.diagnostics.closed(path);
        self.in_flight.forget(path);
        if self
            .completion
            .as_ref()
            .is_some_and(|c: &CompletionPopup| c.path == path)
        {
            self.completion = None;
        }
        if self
            .rename_input
            .as_ref()
            .is_some_and(|r: &RenameInput| r.path == path)
        {
            self.rename_input = None;
        }
    }

    /// Close every popup (Escape, or a click elsewhere).
    pub(crate) fn dismiss(&mut self) -> bool {
        let open: bool = self.completion.is_some()
            || self.hover.is_some()
            || self.actions.is_some()
            || self.rename_input.is_some()
            || self.rename_preview.is_some();
        self.completion = None;
        self.hover = None;
        self.actions = None;
        self.rename_input = None;
        self.rename_preview = None;
        open
    }
}

/// Sort rank: errors first, unknown last.
pub(crate) fn rank(severity: Option<Severity>) -> u8 {
    match severity {
        Some(Severity::Error) => 0,
        Some(Severity::Warning) => 1,
        Some(Severity::Information) => 2,
        Some(Severity::Hint) => 3,
        None => 4,
    }
}
