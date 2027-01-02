//! How a run ended (BB-BUG-117): its verdict, the test, its time and the
//! first line of its error, kept until the next run.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::ExplorerView;
use bb_testkit::{Fqn, Leaf, RunReport, SpecResult, Verdict};

/// The last run's end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ended {
    pub(crate) verdict: Verdict,
    /// `Passed · 14 s`, or the counts of several tests.
    pub(crate) head: String,
    /// The test a click shows: the only one, or the first that failed.
    pub(crate) test: Option<(PathBuf, Fqn)>,
    /// The first line of its error.
    pub(crate) why: String,
}

impl Ended {
    fn plain(verdict: Verdict, head: &str, why: &str) -> Self {
        Self {
            verdict,
            head: head.to_owned(),
            test: None,
            why: first_line(why),
        }
    }
}

fn first_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|line: &&str| !line.is_empty())
        .unwrap_or_default()
        .to_owned()
}

/// `850 ms`, `14 s` or `2 min 5 s`.
fn time(took: Duration) -> String {
    match took.as_secs() {
        0 => format!("{} ms", took.as_millis()),
        s @ 1..=59 => format!("{s} s"),
        s => format!("{} min {} s", s / 60, s % 60),
    }
}

/// How `results` of `took` in all ended; `None` with no result.
pub(crate) fn of_results(results: &[(&Path, &SpecResult)], took: Duration) -> Option<Ended> {
    let (mut pass, mut fail, mut skip): (usize, usize, usize) = (0, 0, 0);
    for (_, result) in results {
        match result.outcome.verdict() {
            Verdict::Pass => pass += 1,
            Verdict::Fail => fail += 1,
            Verdict::Skip => skip += 1,
        }
    }
    let verdict: Verdict = match (pass, fail) {
        (_, 1..) => Verdict::Fail,
        (1.., _) => Verdict::Pass,
        _ => Verdict::Skip,
    };
    let (path, shown): &(&Path, &SpecResult) = results
        .iter()
        .find(|(_, r): &&(&Path, &SpecResult)| r.outcome.verdict() == verdict)?;
    let head: String = if results.len() == 1 {
        let word: &str = match verdict {
            Verdict::Pass => "Passed",
            Verdict::Fail => "Failed",
            Verdict::Skip => "Skipped",
        };
        format!("{word} · {}", time(shown.duration))
    } else {
        let counts: Vec<String> = [(fail, "failed"), (pass, "passed"), (skip, "skipped")]
            .into_iter()
            .filter(|(n, _): &(usize, &str)| *n > 0)
            .map(|(n, word): (usize, &str)| format!("{n} {word}"))
            .collect();
        format!("{} · {}", counts.join(", "), time(took))
    };
    let named: bool = results.len() == 1 || verdict == Verdict::Fail;
    Some(Ended {
        verdict,
        head,
        test: named.then(|| (path.to_path_buf(), shown.fqn.clone())),
        why: first_line(shown.message.as_deref().unwrap_or_default()),
    })
}

/// How a run's `reports` ended. A run that gave no result is red: nothing
/// shows that its tests passed.
pub(crate) fn of_reports(reports: &[(PathBuf, Result<RunReport, String>)], stopped: bool) -> Ended {
    if stopped {
        return Ended::plain(Verdict::Skip, "Stopped", "");
    }
    let mut results: Vec<(&Path, &SpecResult)> = Vec::new();
    let mut took: Duration = Duration::ZERO;
    let mut missing: Option<&Fqn> = None;
    for (path, report) in reports {
        match report {
            Err(error) => return Ended::plain(Verdict::Fail, "Run failed", error),
            Ok(report) => {
                took = took.saturating_add(report.elapsed);
                for leaf in &report.leaves {
                    match leaf {
                        Leaf::Ran(result) => results.push((path, result)),
                        Leaf::Missing(name) => missing = missing.or(Some(name)),
                    }
                }
            }
        }
    }
    let ended: Option<Ended> = of_results(&results, took);
    match (ended, missing) {
        (Some(ended), None) => ended,
        (Some(ended), Some(_)) if ended.verdict == Verdict::Fail => ended,
        (_, Some(name)) => Ended::plain(Verdict::Fail, "No result", name.as_str()),
        (None, None) => Ended::plain(Verdict::Fail, "No test ran", ""),
    }
}

/// A debugged test ended: its result is kept and said as a run's is.
pub(crate) fn debugged(view: &mut ExplorerView, project: &Path, results: Vec<SpecResult>) {
    let took: Duration = results.iter().map(|r: &SpecResult| r.duration).sum();
    let all: Vec<(&Path, &SpecResult)> =
        results.iter().map(|r: &SpecResult| (project, r)).collect();
    view.tests.live.last = of_results(&all, took);
    for result in results {
        view.tests.model.record(project, result);
    }
}
