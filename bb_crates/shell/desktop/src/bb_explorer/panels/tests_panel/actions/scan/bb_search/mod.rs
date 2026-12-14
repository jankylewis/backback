//! The filter's search (Enter or a paste in it): a test of a project never
//! opened must show too. Listed projects with a matching test open at once;
//! the others are listed, one at a time, when their own `.cs` files hold the
//! filter's longest word. Nothing is listed while the filter is only typed.
//! The search also finds the tests whose head holds the filter (an ADO case
//! id, a display name: BB-BUG-101); the rows show them while it stands.

mod bb_sources;

use std::collections::VecDeque;
use std::path::PathBuf;

pub(crate) use bb_sources::first_named;
pub(crate) use bb_sources::holding;
use bb_sources::not_shown;
pub(crate) use bb_sources::Named;
use bb_testkit::Fqn;
use gpui::{AsyncWindowContext, Context, WeakEntity, Window};

use crate::tests_panel::model::ProjectTests;
use crate::tests_panel::Scan;
use crate::ExplorerView;

/// The shortest word searched for: a shorter one is in every project.
const MIN_WORD: usize = 3;

/// Where the filter's search is.
#[derive(Debug, Default)]
pub(crate) struct Search {
    /// The filter text searched for last.
    text: String,
    /// Counts the searches: an older one's answer is dropped.
    round: u64,
    /// The sources are being read.
    finding: bool,
    /// Projects still to list, in order.
    queue: VecDeque<PathBuf>,
    /// The tests whose head holds the searched filter.
    named: Named,
}

/// No test named: a filter typed but not searched yet.
static NONE: Named = Named::new();

impl Search {
    /// The tests named by `filter`'s search; none until it is searched.
    pub(crate) fn named(&self, filter: &str) -> &Named {
        if self.text == filter.trim() {
            &self.named
        } else {
            &NONE
        }
    }

    /// Whether `filter` is the text searched last (BB-BUG-104).
    pub(crate) fn searched(&self, filter: &str) -> bool {
        self.text == filter.trim()
    }

    /// Whether the sources are being read.
    pub(crate) fn finding(&self) -> bool {
        self.finding
    }
}

/// `filter` as the rows compare it: trimmed, ASCII lower case.
pub(crate) fn lowered(filter: &str) -> String {
    filter.trim().to_ascii_lowercase()
}

/// Whether `fqn` shows under the [`lowered`] filter: an empty one shows all,
/// else its full name holds it or its head does ([`Search::named`]).
pub(crate) fn holds(fqn: &Fqn, lowered: &str, named: &Named) -> bool {
    lowered.is_empty()
        || fqn.as_str().to_ascii_lowercase().contains(lowered)
        || bb_sources::names(named, fqn)
}

/// The word a filter is searched by in the sources: its longest run of
/// letters, digits and `_` (a name out of `Ns.Class.Name(1)`).
pub(crate) fn word(filter: &str) -> Option<&str> {
    filter
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .max_by_key(|part: &&str| part.chars().count())
        .filter(|part: &&str| part.chars().count() >= MIN_WORD)
}

/// Enter or a paste in the filter. Before the projects are known nothing
/// happens: the row's hint stays, so Enter can be pressed again.
pub(crate) fn search(view: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>) {
    if view.tests.scan != Scan::Done {
        return;
    }
    let text: String = view.tests.filter.trim().to_owned();
    view.tests.search.queue.clear();
    view.tests.search.text.clone_from(&text);
    view.tests.search.round = view.tests.search.round.wrapping_add(1);
    view.tests.search.finding = false;
    view.tests.search.named.clear();
    view.tests.message = None;
    cx.notify();
    let Some(needle): Option<String> = word(&text).map(str::to_owned) else {
        return;
    };
    super::stale::check(view, window, cx);
    let all: Vec<PathBuf> = view.tests.model.projects().keys().cloned().collect();
    let lower: String = lowered(&text);
    open_listed(view, &all, &lower);
    view.tests.search.finding = true;
    let round: u64 = view.tests.search.round;
    let job: gpui::Task<(Vec<PathBuf>, Named)> = cx
        .background_executor()
        .spawn(async move { holding(&all, &all, &needle, &lower) });
    cx.spawn_in(
        window,
        async move |view: WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext| {
            let found: (Vec<PathBuf>, Named) = job.await;
            view.update_in(
                cx,
                |view: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>| {
                    found_projects(view, (round, found), window, cx);
                },
            )
            .ok();
        },
    )
    .detach();
}

/// Open each listed project that has a test under `lower` and `named`.
fn open_listed(view: &mut ExplorerView, all: &[PathBuf], lower: &str) {
    let named: Named = std::mem::take(&mut view.tests.search.named);
    for path in all {
        let Some(project): Option<&mut ProjectTests> = view.tests.model.project_mut(path) else {
            continue;
        };
        if project
            .specs
            .keys()
            .any(|fqn: &Fqn| holds(fqn, lower, &named))
        {
            project.expanded = true;
        }
    }
    view.tests.search.named = named;
}

/// The sources were read for search `round`: open the listed projects with a
/// named test, list the unlisted ones that hold the word.
fn found_projects(
    view: &mut ExplorerView,
    (round, (holders, named)): (u64, (Vec<PathBuf>, Named)),
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    if round != view.tests.search.round {
        return;
    }
    view.tests.search.finding = false;
    view.tests.search.named = named;
    let held: bool = !holders.is_empty();
    let lower: String = lowered(&view.tests.search.text);
    open_listed(view, &holders, &lower);
    let found: Vec<PathBuf> = holders
        .into_iter()
        .filter(|path: &PathBuf| {
            view.tests
                .model
                .projects()
                .get(path)
                .is_some_and(|project: &ProjectTests| project.specs.is_empty())
        })
        .collect();
    let named: &Named = &view.tests.search.named;
    let shown: bool = view
        .tests
        .model
        .projects()
        .values()
        .any(|project: &ProjectTests| {
            project
                .specs
                .keys()
                .any(|fqn: &Fqn| holds(fqn, &lower, named))
        });
    if found.is_empty() && !shown {
        view.tests.message = Some(not_shown(&view.tests.search, held));
    }
    view.tests.search.queue = found.into();
    list_next(view, window, cx);
    cx.notify();
}

/// List the search's next project. One at a time: nothing starts while any
/// project is being listed, and every list that ends calls this again. A
/// filter changed since the search drops the rest.
pub(crate) fn list_next(
    view: &mut ExplorerView,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    if view.tests.filter.trim() != view.tests.search.text {
        view.tests.search.queue.clear();
    }
    let listing: bool = view
        .tests
        .model
        .projects()
        .values()
        .any(|project: &ProjectTests| project.loading);
    if listing {
        return;
    }
    while let Some(path) = view.tests.search.queue.pop_front() {
        let Some(project): Option<&mut ProjectTests> = view.tests.model.project_mut(&path) else {
            continue;
        };
        project.expanded = true;
        if project.specs.is_empty() {
            super::super::start_list(view, (path, false), window, cx);
            return;
        }
    }
}

/// What the filter row says of the search: that it runs, or how to start it
/// while some project has not been listed.
pub(crate) fn hint(view: &ExplorerView) -> Option<&'static str> {
    if view.tests.search.finding {
        return Some("Searching the sources…");
    }
    let text: &str = view.tests.filter.trim();
    let unlisted: bool = view
        .tests
        .model
        .projects()
        .values()
        .any(|project: &ProjectTests| project.specs.is_empty());
    (view.tests.search.text != text && unlisted && word(text).is_some())
        .then_some("Enter: search every project")
}
