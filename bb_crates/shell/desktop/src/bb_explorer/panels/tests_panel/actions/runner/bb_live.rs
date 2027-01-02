//! A run's live view (BB-FEAT-127): while a test runs, its output lines
//! come into the Output box as the process prints them, and the header and
//! the running row show the time and the step it is on.

use std::time::{Duration, Instant};

use std::path::PathBuf;

use bb_testkit::{RunHandle, RunReport};
use gpui::{AsyncWindowContext, Context, WeakEntity, Window};

use crate::ExplorerView;

/// How often the view reads new lines while a test runs.
const TICK: Duration = Duration::from_millis(500);
/// The prefix a step line carries (`MbStep` and Apex steps print it).
const STEP: &str = "[step] ";

/// The live state of the run under way; `Default` while none runs.
#[derive(Debug, Default)]
pub(crate) struct Live {
    pub(crate) started: Option<Instant>,
    /// Lines of the handle already in the Output box.
    seen: usize,
    /// The last step line, without its prefix.
    pub(crate) step: Option<String>,
    /// How the last run ended, until the next one (BB-BUG-117).
    pub(crate) last: Option<super::ended::Ended>,
    /// The picked test's row must scroll into sight when it is next drawn.
    pub(crate) reveal: std::cell::Cell<bool>,
    /// The picked test's place among its project's rows, as last drawn.
    pub(crate) picked_at: std::cell::Cell<Option<usize>>,
}

impl Live {
    /// Seconds since the run began; 0 when none runs.
    pub(crate) fn seconds(&self) -> u64 {
        self.started.map_or(0, |at: Instant| at.elapsed().as_secs())
    }

    /// What the header says while a test runs.
    pub(crate) fn header(&self) -> String {
        let mut text: String = format!("Running {}s", self.seconds());
        if let Some(step) = &self.step {
            text.push_str(" · ");
            text.push_str(step);
        }
        text
    }
}

/// A run began: the Output box opens and the view reads `handle` each tick
/// until the run ends (the handle is no longer the panel's).
pub(crate) fn watch(
    view: &mut ExplorerView,
    handle: RunHandle,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    view.tests.live = Live {
        started: Some(Instant::now()),
        ..Live::default()
    };
    view.tests.output_open = true;
    cx.spawn_in(
        window,
        async move |weak: WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext| loop {
            cx.background_executor().timer(TICK).await;
            let going: gpui::Result<bool> = weak.update(
                cx,
                |v: &mut ExplorerView, cx: &mut Context<ExplorerView>| {
                    let mine: bool = v
                        .tests
                        .stop
                        .as_ref()
                        .is_some_and(|h: &RunHandle| h.same_run(&handle));
                    if mine {
                        take_lines(v, &handle);
                        cx.notify();
                    }
                    mine
                },
            );
            if !going.is_ok_and(|mine: bool| mine) {
                break;
            }
        },
    )
    .detach();
}

/// The new lines of `handle` into the Output box; the last step line kept.
pub(crate) fn take_lines(view: &mut ExplorerView, handle: &RunHandle) {
    let (lines, total): (Vec<String>, usize) = handle.lines_since(view.tests.live.seen);
    view.tests.live.seen = total;
    for line in lines {
        if let Some(step) = line.trim_start().strip_prefix(STEP) {
            view.tests.live.step = Some(step.to_owned());
        }
        view.tests.output.push_str(&line);
        view.tests.output.push('\n');
    }
}

/// The run ended: how it did is kept, the live state clears, and a report's whole output
/// replaces the live lines; with no report they stay, to show what failed.
pub(crate) fn finish(view: &mut ExplorerView, reports: &[(PathBuf, Result<RunReport, String>)]) {
    let stopped: bool = view.tests.stop.as_ref().is_some_and(RunHandle::stopped);
    view.tests.live = Live {
        last: Some(super::ended::of_reports(reports, stopped)),
        ..Live::default()
    };
    if reports
        .iter()
        .any(|(_, r): &(PathBuf, Result<RunReport, String>)| r.is_ok())
    {
        view.tests.output.clear();
    }
}

/// ■ Stop: the handle stops the run and its processes.
pub(crate) fn stop(view: &mut ExplorerView, cx: &mut Context<ExplorerView>) {
    if let Some(flag) = &view.tests.stop {
        flag.stop();
        view.tests.message = Some(String::from("Stopping…"));
    }
    cx.notify();
}
