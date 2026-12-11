//! A session with Roslyn (`bb_session`), its document sync (`sync`), and
//! the pump that reads what the server sends on its own.

pub(crate) mod bb_session;
mod sync;

use std::sync::Arc;

use bb_lsp::{roslyn, Incoming};
use lsp_types::PublishDiagnosticsParams;
use tokio::sync::mpsc;
use tokio::sync::Notify;

use crate::model::bb_doc::DocVersion;
use crate::model::store::{Entry, Recorded, Store};
use crate::model::DocUri;

/// Keep reading server messages so the reader never blocks on a full
/// channel; write each one to the run log, signal `refresh` when the lists
/// may be stale, and keep each pushed `publishDiagnostics` per document unless a newer version is
/// stored.
pub(crate) async fn pump<W: std::io::Write>(
    mut incoming: mpsc::Receiver<Incoming>,
    (store, refresh): (Store, Arc<Notify>),
    mut log: W,
) {
    while let Some(message) = incoming.recv().await {
        // A log that stops accepting lines must not stop the drain: the
        // reader would block and every later request would time out.
        let text: &str = roslyn::log_incoming(&message, &mut log).unwrap_or_default();
        if crate::features::diagnostics::refresh_requested(&message, text) {
            refresh.notify_one();
        }
        let Incoming::Notification { method, params }: Incoming = message else {
            continue;
        };
        if method != "textDocument/publishDiagnostics" {
            continue;
        }
        let Some(report): Option<PublishDiagnosticsParams> =
            params.and_then(|p: serde_json::Value| serde_json::from_value(p).ok())
        else {
            continue;
        };
        let DocUri::File(path): DocUri = DocUri::from_url(&report.uri) else {
            continue;
        };
        let entry: Entry = Entry {
            version: report.version.and_then(DocVersion::from_wire),
            list: report.diagnostics,
        };
        match store.record(&path, entry) {
            Ok(Recorded::Kept | Recorded::Stale) => {}
            // Every reader now fails with the same error; the log says when.
            Err(error) => {
                let _logged: std::io::Result<()> = writeln!(log, "backback: {error}");
            }
        }
    }
}
