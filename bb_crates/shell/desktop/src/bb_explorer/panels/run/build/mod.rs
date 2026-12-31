//! Build (Cmd+Shift+B): `dotnet build` on the solution in the background;
//! its errors and warnings list in the panel under the editor, and a click
//! goes to the place. Never with `--no-write`: a build writes bin/ and obj/.

mod bb_parse;
mod run;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use bb_intel::{DocPath, DocUri, Location, Span};
use bb_text::LspPoint;
use gpui::{AsyncWindowContext, Context, WeakEntity, Window};

pub(crate) use bb_parse::{issues, Issue, Severity};

use crate::intel::bb_worker::protocol::Place;
use crate::intel::model::popups::{Pick, PlacesPanel};
use crate::ExplorerView;

#[derive(Clone, Debug, PartialEq, Default, gpui::Action)]
#[action(namespace = backback)]
pub(crate) struct BuildSolution;

pub(crate) fn on_build(
    view: &mut ExplorerView,
    _: &BuildSolution,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    let root: PathBuf = view.root.clone();
    let target: PathBuf = crate::intel::bb_worker::find_solution(&root).unwrap_or(root);
    build(view, &target, window, cx);
}

/// Build Solution in the Explorer's menu, on the row's solution.
pub(crate) fn build_picked(
    view: &mut ExplorerView,
    solution: Option<PathBuf>,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    if let Some(solution) = solution {
        build(view, &solution, window, cx);
    }
}

fn build(
    view: &mut ExplorerView,
    target: &Path,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    if refused(view, cx) {
        return;
    }
    let started: Result<run::Running, String> = run::start(target);
    let title: String = format!("Building {}...", short(target, &view.root));
    launch(view, (started, title, issues), window, cx);
}

/// `--no-write` keeps the workspace unchanged, and a build writes into it.
fn refused(view: &mut ExplorerView, cx: &mut Context<ExplorerView>) -> bool {
    if view.tabs.no_write() {
        view.report(&"Build refused: --no-write keeps the solution unchanged");
        cx.notify();
    }
    view.tabs.no_write()
}

/// How a build's output becomes issues.
type Reader = fn(&str, &Path) -> Vec<Issue>;

/// Wait for a started build in the background, then list its issues.
fn launch(
    view: &mut ExplorerView,
    (started, title, reader): (Result<run::Running, String>, String, Reader),
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    let root: PathBuf = view.root.clone();
    let running: run::Running = match started {
        Ok(running) => running,
        Err(error) => {
            view.report(&format!("Build could not run: {error}"));
            cx.notify();
            return;
        }
    };
    view.status = Some(title);
    cx.notify();
    let build: gpui::Task<Result<run::Done, String>> = cx
        .background_executor()
        .spawn(async move { run::wait(running) });
    cx.spawn_in(
        window,
        async move |view: WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext| {
            let result: Result<Vec<Issue>, String> = build
                .await
                .and_then(|done: run::Done| read(&done, reader, &root));
            let _closed: gpui::Result<()> = view.update(
                cx,
                |v: &mut ExplorerView, cx: &mut Context<ExplorerView>| {
                    finish(v, result);
                    cx.notify();
                },
            );
        },
    )
    .detach();
}

/// The issues of a build that ended. One that failed and names no error
/// never reads as a success (BB-BUG-112): its last words are the error.
fn read(done: &run::Done, reader: Reader, root: &Path) -> Result<Vec<Issue>, String> {
    let found: Vec<Issue> = reader(&done.output, root);
    let named: bool = found.iter().any(|i: &Issue| i.severity == Severity::Error);
    if done.worked || named {
        return Ok(found);
    }
    let mut lines: std::str::Lines<'_> = done.output.trim_end().lines();
    Err(lines
        .next_back()
        .unwrap_or("it failed and said nothing")
        .trim()
        .to_owned())
}

pub(crate) fn finish(view: &mut ExplorerView, result: Result<Vec<Issue>, String>) {
    let found: Vec<Issue> = match result {
        Ok(found) => found,
        Err(error) => {
            view.report(&format!("Build could not run: {error}"));
            return;
        }
    };
    let errors: usize = found
        .iter()
        .filter(|i: &&Issue| i.severity == Severity::Error)
        .count();
    let warnings: usize = found.len() - errors;
    let title: String = if errors == 0 {
        format!("Build succeeded: {}", count(warnings, "warning"))
    } else {
        format!(
            "Build failed: {}, {}",
            count(errors, "error"),
            count(warnings, "warning")
        )
    };
    view.status = Some(title.clone());
    view.intel.references = Some(PlacesPanel {
        title,
        places: found.iter().filter_map(place).collect(),
        pick: Pick::default(),
    });
}

fn place(issue: &Issue) -> Option<Place> {
    let at: LspPoint = LspPoint {
        line: issue.line.saturating_sub(1),
        character: issue.column.saturating_sub(1),
    };
    let kind: &str = match issue.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };
    Some(Place {
        location: Location {
            uri: DocUri::File(DocPath::new(issue.path.clone()).ok()?),
            span: Span { start: at, end: at },
        },
        preview: format!("{kind} {}", issue.text),
    })
}

/// `1 error`, `2 errors`.
fn count(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}

fn short(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}
