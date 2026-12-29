//! The TESTS list's plain rows: a label, no match, and what an open
//! project shows.

use bb_ui::bb_theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, Context};

use crate::{color, ExplorerView};
use std::path::Path;

pub(in super::super) fn label(text: impl Into<String>, theme: Theme) -> AnyElement {
    div()
        .min_h(px(24.0))
        .px_2()
        .text_color(color(theme.text_dim))
        .child(text.into())
        .into_any_element()
}

/// The row under an open project that shows no test for the filter: a typed
/// filter matches test names only until it is searched (BB-BUG-104).
pub(in super::super) fn no_match(
    view: &ExplorerView,
    path: &Path,
    theme: Theme,
) -> Option<AnyElement> {
    let text: &str = view.tests.filter.trim();
    if text.is_empty() {
        return None;
    }
    let said: String = if !view.tests.search.searched(text) {
        format!("  No test name holds \"{text}\". Press Enter or ⌕ to search the sources")
    } else if view.tests.search.finding() {
        String::from("  Searching the sources…")
    } else if let Some(test) = crate::tests_panel::find::first_named(&view.tests.search, text) {
        format!("  \"{text}\" is in {test}, not in the last build: Build to list it")
    } else {
        format!("  No test holds \"{text}\"")
    };
    let selector: String = format!(
        "test-project-nomatch-{}",
        super::super::rows::project_name(path)
    );
    Some(
        div()
            .debug_selector(move || selector)
            .child(label(said, theme))
            .into_any_element(),
    )
}

/// The rows under an open project: listing, its error, its tests, or why
/// none shows for the filter.
pub(in super::super) fn open_rows(
    view: &ExplorerView,
    (path, project): (&std::path::Path, &crate::tests_panel::model::ProjectTests),
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> Vec<AnyElement> {
    if project.loading {
        return vec![label("  Discovering tests…", theme)];
    }
    if let Some(error) = &project.error {
        // A list error (a missing pytest's install hint) is read by tests.
        let selector: String = format!(
            "test-project-error-{}",
            super::super::rows::project_name(path)
        );
        return vec![div()
            .debug_selector(move || selector)
            .child(label(format!("  {error}"), theme))
            .into_any_element()];
    }
    let specs: Vec<AnyElement> = super::super::rows::spec_rows(view, path, project, theme, cx);
    if specs.is_empty() {
        return no_match(view, path, theme).into_iter().collect();
    }
    specs
}
