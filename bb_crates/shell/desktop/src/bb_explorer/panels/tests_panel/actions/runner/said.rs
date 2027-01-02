//! A run in the status bar, whatever panel shows (BB-BUG-117): `Running 12s
//! · step`, then how it ended. A click shows the test in TESTS. The gutter's
//! ▶ takes the test's last verdict.

use std::collections::BTreeSet;
use std::path::PathBuf;

use bb_testkit::{Fqn, FqnParts, SpecResult, Verdict};
use bb_ui::{Rgb, Theme};
use gpui::{div, prelude::*, AnyElement, Context, Window};

use super::ended::Ended;
use crate::tests_panel::model::ProjectTests;
use crate::tests_panel::{Group, Input};
use crate::{color, ExplorerView};

/// A verdict's sign and ink, as its TESTS row has.
fn sign(verdict: Verdict, theme: Theme) -> (&'static str, Rgb) {
    match verdict {
        Verdict::Pass => ("✓", theme.ok),
        Verdict::Fail => ("✕", theme.error),
        Verdict::Skip => ("○", theme.warn),
    }
}

/// The gutter's sign for the test `fqn`: ▶, ◌ while it runs, else its last
/// verdict; the worst one of a parameterised test's cases.
pub(crate) fn gutter(view: &ExplorerView, test: Option<&(PathBuf, Fqn)>) -> (&'static str, Rgb) {
    let play: (&str, Rgb) = ("▶", view.theme.accent);
    let Some((path, fqn)): Option<&(PathBuf, Fqn)> = test else {
        return play;
    };
    let method: &str = fqn.method();
    let running: bool = (view.tests.running_specs.get(path))
        .is_some_and(|names: &BTreeSet<Fqn>| names.iter().any(|n: &Fqn| n.method() == method));
    if running {
        return ("◌", view.theme.accent);
    }
    let Some(project): Option<&ProjectTests> = view.tests.model.projects().get(path) else {
        return play;
    };
    let verdicts: Vec<Verdict> = project
        .specs
        .iter()
        .filter(|(name, _): &(&Fqn, &Option<SpecResult>)| name.method() == method)
        .filter_map(|(_, r): (&Fqn, &Option<SpecResult>)| r.as_ref())
        .map(|r: &SpecResult| r.outcome.verdict())
        .collect();
    [Verdict::Fail, Verdict::Pass, Verdict::Skip]
        .into_iter()
        .find(|v: &Verdict| verdicts.contains(v))
        .map_or(play, |v: Verdict| sign(v, view.theme))
}

/// One line that gives up its room and is cut when the bar is too narrow.
fn cut(text: String) -> gpui::Div {
    crate::intel::view::one_line(24.0)
        .flex_shrink(1.0)
        .min_w(gpui::px(0.0))
        .child(text)
}

/// The status bar's part for the run; its verdict keeps its room; `None` before the first one.
pub(crate) fn line(view: &ExplorerView, cx: &mut Context<ExplorerView>) -> Option<AnyElement> {
    let theme: Theme = view.theme;
    let (ink, head, name, why): (Rgb, String, String, String) = if view.tests.busy.is_some() {
        let running: String = format!("◌ {}", view.tests.live.header());
        (theme.accent, running, String::new(), String::new())
    } else {
        let last: &Ended = view.tests.live.last.as_ref()?;
        let (icon, ink): (&str, Rgb) = sign(last.verdict, theme);
        let name: String = (last.test.as_ref())
            .map_or_else(String::new, |(_, fqn): &(PathBuf, Fqn)| {
                fqn.parts().spec.to_owned()
            });
        (ink, format!("{icon} {}", last.head), name, last.why.clone())
    };
    let part: gpui::Stateful<gpui::Div> = div()
        .id("run-result")
        .debug_selector(|| String::from("run-result"))
        .min_w(gpui::px(0.0))
        .flex()
        .gap_2()
        .pr_4()
        .overflow_hidden()
        .cursor_pointer()
        .child(cut(head).text_color(color(ink)).flex_none().max_w_full())
        .when(!name.is_empty(), |row: gpui::Stateful<gpui::Div>| {
            row.child(cut(name))
        })
        .when(!why.is_empty(), |row: gpui::Stateful<gpui::Div>| {
            row.child(cut(why).text_color(color(theme.error)))
        })
        .on_click(cx.listener(
            |view: &mut ExplorerView,
             _: &gpui::ClickEvent,
             window: &mut Window,
             cx: &mut Context<ExplorerView>| reveal(view, window, cx),
        ));
    Some(part.into_any_element())
}

/// TESTS opens at the run's test: its groups open, its row picked and
/// scrolled into sight. TESTS turned off in Settings is turned on.
fn reveal(view: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>) {
    if !crate::settings::typography(cx).shown.tests {
        crate::settings::update_with(cx, |t: &mut bb_ui::Typography| t.shown.tests = true);
    }
    crate::tests_panel::open(view, window, cx);
    let last: Option<&Ended> = view.tests.live.last.as_ref();
    let Some((path, fqn)): Option<(PathBuf, Fqn)> = last.and_then(|l: &Ended| l.test.clone())
    else {
        return;
    };
    // A filter typed before could hide the row.
    view.tests.filter = crate::quick_open::TextLine::default();
    view.tests.input = Input::None;
    if let Some(project) = view.tests.model.project_mut(&path) {
        project.expanded = true;
    }
    let parts: FqnParts<'_> = fqn.parts();
    let owner: String = if parts.namespace.is_empty() {
        parts.class.to_owned()
    } else {
        format!("{}.{}", parts.namespace, parts.class)
    };
    for group in [
        Group::Namespace(parts.namespace.to_owned()),
        Group::Class(owner),
        Group::Method(fqn.method().to_owned()),
    ] {
        view.tests.opened.insert((path.clone(), group));
    }
    view.tests.live.reveal.set(true);
    crate::tests_panel::select_spec(view, &path, &fqn, cx);
}
