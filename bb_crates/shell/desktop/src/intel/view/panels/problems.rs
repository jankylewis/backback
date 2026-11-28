use std::path::Path;

use bb_intel::{Diagnostic, DocPath, DocUri, Location, Severity};
use bb_ui::bb_theme::Theme;
use gpui::{AnyElement, Context};

use super::place_row;
use crate::intel::bb_worker::protocol::Place;
use crate::ExplorerView;

pub(super) fn problem_rows(
    view: &ExplorerView,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> (String, Vec<AnyElement>) {
    let problems: Vec<(&Path, &Diagnostic)> = view.intel.problems_in(&view.root);
    let title: String = format!("Problems ({})", problems.len());
    let rows: Vec<AnyElement> = problems
        .into_iter()
        .enumerate()
        .filter_map(|(i, (path, d)): (usize, (&Path, &Diagnostic))| {
            let place: Place = Place {
                location: Location {
                    uri: DocUri::File(DocPath::new(path.to_path_buf()).ok()?),
                    span: d.span,
                },
                preview: format!(
                    "{} {} {}",
                    severity_word(d.severity),
                    d.code.clone().unwrap_or_default(),
                    d.message
                ),
            };
            Some(place_row((i, false), place, &view.root, theme, cx))
        })
        .collect();
    (title, rows)
}

fn severity_word(severity: Option<Severity>) -> &'static str {
    match severity {
        Some(Severity::Error) => "error",
        Some(Severity::Warning) => "warning",
        Some(Severity::Information) => "info",
        Some(Severity::Hint) => "hint",
        None => "note",
    }
}
