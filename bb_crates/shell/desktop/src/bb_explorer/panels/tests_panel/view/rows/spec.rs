//! One spec's row: its verdict, name and time; a click shows its result
//! and opens its source (BB-BUG-025); ▶ runs it, ■ stops it (BB-BUG-026);
//! Debug, or Debug in its right-click menu, debugs it; while debugged, a
//! red ■ in place of its verdict stops it (BB-FEAT-081).

use super::super::button;
use crate::tests_panel::model::ProjectTests;
use crate::ExplorerView;
use bb_testkit::{Fqn, Outcome, SpecResult};
use bb_ui::bb_theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, AsyncWindowContext, Context, WeakEntity, Window};
use std::path::{Path, PathBuf};

fn spec_display(
    fqn: &Fqn,
    result: Option<&SpecResult>,
    running: bool,
    theme: Theme,
) -> (&'static str, String, bb_ui::Rgb) {
    let icon: &str = if running {
        "◌"
    } else {
        match result.map(|r: &SpecResult| r.outcome) {
            Some(Outcome::Passed) => "✓",
            Some(Outcome::Failed) => "✕",
            Some(Outcome::NotExecuted | Outcome::Inconclusive) => "○",
            None => "·",
        }
    };
    let name: &str = if fqn.as_str().contains('(') {
        fqn.as_str().get(fqn.method().len()..).unwrap_or_default()
    } else {
        fqn.parts().spec
    };
    let duration: String = result.map_or_else(String::new, |r: &SpecResult| {
        format!("  {} ms", r.duration.as_millis())
    });
    let ink: bb_ui::Rgb = if running {
        theme.accent
    } else {
        match result.map(|r: &SpecResult| r.outcome) {
            Some(Outcome::Passed) => theme.ok,
            Some(Outcome::Failed) => theme.error,
            Some(Outcome::NotExecuted | Outcome::Inconclusive) => theme.warn,
            None => theme.text_dim,
        }
    };
    (icon, format!("      {name}{duration}"), ink)
}

pub(super) fn spec_row(
    path: PathBuf,
    fqn: Fqn,
    (result, run, seconds): (Option<&SpecResult>, super::menu::Run, u64),
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> AnyElement {
    let running: bool = run == super::menu::Run::Running;
    let (icon, shown, ink): (&str, String, bb_ui::Rgb) = spec_display(&fqn, result, running, theme);
    // How long it has run so far (BB-FEAT-127).
    let label: String = if running {
        format!("{shown} · {seconds}s")
    } else {
        shown
    };
    let select_path: PathBuf = path.clone();
    let select_fqn: Fqn = fqn.clone();
    let debug_name: String = format!("test-spec-{}", fqn.as_str());
    let debug_id: String = format!("test-debug-{}", fqn.as_str());
    div()
        .id(format!("test-spec-{}", fqn.as_str()))
        .debug_selector(move || debug_name)
        .min_h(px(24.0))
        .px_2()
        .flex()
        .justify_between()
        .cursor_pointer()
        .child(super::menu::verdict(run, (icon, ink), &fqn, theme, cx))
        .child(label)
        .child(play_or_stop(path.clone(), fqn.clone(), running, theme, cx))
        .child(debug_button(
            debug_id,
            (path.clone(), fqn.clone()),
            theme,
            cx,
        ))
        .map(|row: gpui::Stateful<gpui::Div>| super::menu::on_right_click(row, (path, fqn), cx))
        .on_click(cx.listener(
            move |view: &mut ExplorerView,
                  _: &gpui::ClickEvent,
                  window: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                open_spec(view, &select_path, &select_fqn, window, cx);
            },
        ))
        .into_any_element()
}

fn play_or_stop(
    path: PathBuf,
    fqn: Fqn,
    running: bool,
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> impl IntoElement {
    let selector: String = format!("test-stop-{}", fqn.as_str());
    if running {
        return div()
            .id("test-spec-stop")
            .debug_selector(move || selector)
            .child(button(
                "■",
                theme,
                cx,
                |view: &mut ExplorerView,
                 _: &gpui::ClickEvent,
                 _: &mut Window,
                 cx: &mut Context<ExplorerView>| {
                    crate::tests_panel::stop(view, cx);
                },
            ));
    }
    let play: String = format!("test-play-{}", fqn.as_str());
    div()
        .id("test-spec-play")
        .debug_selector(move || play)
        .child(button(
            "▶",
            theme,
            cx,
            move |view: &mut ExplorerView,
                  _: &gpui::ClickEvent,
                  window: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                crate::tests_panel::run_spec(view, path.clone(), fqn.clone(), window, cx);
            },
        ))
}

/// Debug: the test runs under the debugger and stops on its breakpoints.
fn debug_button(
    id: String,
    (path, fqn): (PathBuf, Fqn),
    theme: Theme,
    cx: &mut Context<ExplorerView>,
) -> impl IntoElement {
    let selector: String = id.clone();
    div().id(id).debug_selector(move || selector).child(button(
        "Debug",
        theme,
        cx,
        move |view: &mut ExplorerView,
              _: &gpui::ClickEvent,
              window: &mut Window,
              cx: &mut Context<ExplorerView>| {
            crate::run::bb_debug::session::control::debug_test(
                view,
                path.clone(),
                fqn.clone(),
                window,
                cx,
            );
        },
    ))
}

/// What a click on a spec's row does: show its result, open its source.
pub(crate) fn open_spec(
    view: &mut ExplorerView,
    path: &Path,
    fqn: &Fqn,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    select_spec(view, path, fqn, cx);
    open_source(path, fqn, window, cx);
}

/// Pick `fqn` in TESTS: its row is lit and its result is the output pane's.
pub(crate) fn select_spec(
    view: &mut ExplorerView,
    path: &Path,
    fqn: &Fqn,
    cx: &mut Context<ExplorerView>,
) {
    view.tests.selected = Some((path.to_path_buf(), fqn.clone()));
    view.tests.detail = view
        .tests
        .model
        .projects()
        .get(path)
        .and_then(|project: &ProjectTests| project.specs.get(fqn))
        .and_then(Option::clone);
    cx.notify();
}

/// Find the spec's method in its project's `.cs` files off the UI thread,
/// then open it there; no declaring file is said in the status bar.
fn open_source(project: &Path, fqn: &Fqn, window: &mut Window, cx: &mut Context<ExplorerView>) {
    let dir: PathBuf = project.parent().map(Path::to_path_buf).unwrap_or_default();
    let name: Fqn = fqn.clone();
    let job: gpui::Task<Option<(PathBuf, usize)>> = cx
        .background_executor()
        .spawn(async move { bb_testkit::find_source(&dir, &name) });
    let shown: String = fqn.as_str().to_owned();
    cx.spawn_in(
        window,
        async move |view: WeakEntity<ExplorerView>, cx: &mut AsyncWindowContext| {
            let found: Option<(PathBuf, usize)> = job.await;
            view.update_in(
                cx,
                |view: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>| {
                    match found {
                        Some((file, line)) => {
                            crate::tests_panel::navigation::jump_to(
                                view,
                                (&file, line),
                                window,
                                cx,
                            );
                        }
                        None => view.report(&format!("No source found for {shown}")),
                    }
                },
            )
            .ok();
        },
    )
    .detach();
}
