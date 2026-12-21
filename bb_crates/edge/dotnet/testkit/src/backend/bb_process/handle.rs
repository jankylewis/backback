use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// Output lines a handle keeps; older lines drop (the full output is still
/// in the report at the end).
pub const LIVE_LINES: usize = 5000;

/// A running test's handle, shared by the app and the process: it stops the
/// run and its child processes, and gathers the output lines as the process
/// prints them, so the app can show them before the run ends (BB-FEAT-127).
#[derive(Clone, Debug, Default)]
pub struct RunHandle(Arc<Shared>);

#[derive(Debug, Default)]
struct Shared {
    stopped: AtomicBool,
    live: Mutex<Live>,
}

/// The kept lines, and how many lines came before the first kept one.
#[derive(Debug, Default)]
struct Live {
    dropped: usize,
    lines: VecDeque<String>,
}

impl RunHandle {
    /// Create a handle: not stopped, no output yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Stop the run.
    pub fn stop(&self) {
        self.0.stopped.store(true, Ordering::Release);
    }

    /// Whether the caller asked the run to stop.
    #[must_use]
    pub fn stopped(&self) -> bool {
        self.0.stopped.load(Ordering::Acquire)
    }

    pub(crate) async fn wait(&self) {
        while !self.stopped() {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// Whether `other` is a clone of this handle: the same run.
    #[must_use]
    pub fn same_run(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// One output line, as the process printed it (no line end).
    pub fn push_line(&self, text: &str) {
        let mut live: std::sync::MutexGuard<'_, Live> =
            self.0.live.lock().unwrap_or_else(PoisonError::into_inner);
        live.lines.push_back(text.to_owned());
        if live.lines.len() > LIVE_LINES {
            live.lines.pop_front();
            live.dropped += 1;
        }
    }

    /// The lines from line number `seen` on (0: the first line ever), and
    /// the number to pass next time. Lines that dropped are skipped.
    #[must_use]
    pub fn lines_since(&self, seen: usize) -> (Vec<String>, usize) {
        let live: std::sync::MutexGuard<'_, Live> =
            self.0.live.lock().unwrap_or_else(PoisonError::into_inner);
        let total: usize = live.dropped + live.lines.len();
        let skip: usize = seen.saturating_sub(live.dropped);
        let lines: Vec<String> = live.lines.iter().skip(skip).cloned().collect();
        (lines, total)
    }
}
