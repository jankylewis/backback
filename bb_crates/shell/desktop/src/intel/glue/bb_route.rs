//! Which file's requests reach Roslyn: only a C# file. A file of no
//! language (a README, a `.json`) goes to none (BB-BUG-090: it went to
//! Roslyn).

use std::path::Path;

use bb_text::CharEdit;

use crate::editor::Tab;
use crate::intel::bb_worker::protocol::Request;
use crate::intel::model::{LoadStatus, Sent};
use crate::ExplorerView;

/// What the status bar says for a question about a file of no language.
pub(crate) const NO_SERVER: &str = "No language server for this file";

/// Whether Roslyn serves `path`: a C# source file.
pub(crate) fn serves(path: &Path) -> bool {
    bb_dotnet::is_csharp_source(path)
}

/// Whether `path`'s server is connected and ready for questions.
pub(crate) fn ready_for(view: &ExplorerView, path: &Path) -> bool {
    serves(path) && view.link.is_some() && view.intel.status == LoadStatus::Ready
}

/// Whether the active tab's server is ready.
pub(crate) fn ready_active(view: &ExplorerView) -> bool {
    view.tabs
        .active_tab()
        .is_some_and(|tab: &crate::editor::Tab| ready_for(view, &tab.path))
}

/// What the status bar says when a question about `path` cannot be asked.
pub(crate) fn status_for(view: &ExplorerView, path: &Path) -> String {
    if serves(path) {
        format!("C# server: {}", view.intel.status_label())
    } else {
        String::from(NO_SERVER)
    }
}

/// Send `request` to Roslyn; a request about a file Roslyn does not serve,
/// or sent while Roslyn is not running, is dropped here.
pub(crate) fn send(view: &mut ExplorerView, request: Request) {
    if request.path().is_some_and(|path: &Path| !serves(path)) {
        return;
    }
    let Some(link): Option<&crate::intel::bb_worker::Link> = view.link.as_ref() else {
        return;
    };
    let sent: Option<Sent> = Sent::of(&request);
    if link.send(request) {
        view.intel.sent(sent);
        return;
    }
    view.link = None;
    view.intel
        .server_gone(LoadStatus::Failed(String::from("server thread stopped")));
}

/// Relaunch Roslyn and replay the current text of every open tab.
pub(crate) fn restart(
    view: &mut ExplorerView,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<ExplorerView>,
) {
    if !matches!(
        view.intel.status,
        LoadStatus::Stopped | LoadStatus::Failed(_)
    ) {
        return;
    }
    view.intel.in_flight.clear();
    view.intel.dismiss();
    super::flush(view);
    super::connect(view, window, cx);
    resync_open(view);
    cx.notify();
}

/// Send every C# tab to Roslyn (`didOpen` with the current text). Flush
/// before Roslyn starts, so no other tab's edit or close is lost here.
pub(crate) fn resync_open(view: &mut ExplorerView) {
    let opens: Vec<Request> = view
        .tabs
        .items_mut()
        .iter_mut()
        .filter(|tab: &&mut Tab| serves(&tab.path))
        .map(|tab: &mut Tab| {
            // The text sent below already holds these edits.
            let _edits: Vec<CharEdit> = tab.document.take_char_edits();
            Request::Open {
                path: tab.path.clone(),
                text: tab.document.text(),
            }
        })
        .collect();
    for open in opens {
        send(view, open);
    }
}
