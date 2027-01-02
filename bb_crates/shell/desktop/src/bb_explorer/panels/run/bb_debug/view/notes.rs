//! Notes from the session thread applied to the window: a stop opens its
//! line and fills the Debug panel; a call-stack pick shows its source and
//! variables; the paused line is what the editor highlights.

use std::path::PathBuf;

use bb_ui::bb_theme::Theme;
use gpui::{div, prelude::*, AnyElement, Context, Window};

use crate::color;
use crate::intel::view::one_line;

use crate::run::bb_debug::session::control::{Live, Phase};
use crate::run::bb_debug::session::{Command, Frame, Note, Var};
use crate::ExplorerView;

/// Program output kept for the panel, in chars.
const OUTPUT_CAP: usize = 20_000;

/// One note from the session thread.
pub(crate) fn apply(
    view: &mut ExplorerView,
    note: Note,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    // It comes after the session ended (BB-BUG-066).
    if let Note::TestResults { project, results } = note {
        for result in results {
            view.tests.model.record(&project, result);
        }
        return;
    }
    let Some(live): Option<&mut Live> = view.debug.live.as_mut() else {
        return;
    };
    let label: String = live.label.clone();
    match note {
        Note::Building => view.status = Some(format!("Building {label}...")),
        Note::Running => {
            live.phase = Phase::Running;
            view.debug.tree.forget_children();
            view.status = Some(format!("Running {label}"));
        }
        Note::Stopped {
            reason,
            exception,
            frames,
            vars,
        } => stopped(view, (reason, exception), (frames, vars), window, cx),
        Note::Variables { frame, vars } => {
            variables(live, frame, vars);
            super::inspect::ask_children(view);
        }
        Note::Children { reference, vars } => super::inspect::children(view, reference, vars),
        Note::Evaluated { token, value } => super::inspect::evaluated(view, token, value),
        Note::Output(text) => keep_output(&mut live.output, &text),
        Note::CanSetNext(can) => live.can_set_next = can,
        Note::Refused(why) => refused(view, why),
        Note::Ended(why) => {
            view.debug.live = None;
            view.status = Some(format!("Debugging ended: {why}"));
        }
        Note::TestResults { .. } => {}
        Note::Failed(why) => {
            view.debug.live = None;
            view.report(&format!("Debug failed: {why}"));
        }
    }
}

/// A refusal (Set Next): said twice, so it is never missed (BB-BUG-071).
fn refused(view: &mut ExplorerView, why: String) {
    if let Some(live) = view.debug.live.as_mut() {
        keep_output(&mut live.output, &format!("{why}\n"));
    }
    view.status = Some(why);
}

/// A stop: show the first frame with source and say why and where; on an
/// exception, which one.
fn stopped(
    view: &mut ExplorerView,
    (reason, exception): (String, Option<String>),
    (frames, vars): (Vec<Frame>, Vec<Var>),
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    let name: String = frames
        .first()
        .map(|f: &Frame| f.name.clone())
        .unwrap_or_default();
    let shown: usize = frames
        .iter()
        .position(|f: &Frame| f.path.is_some())
        .unwrap_or(0);
    view.status = Some(match exception.as_deref() {
        Some(what) => format!("Paused on {what} in {name}"),
        None => format!("Paused ({reason}) in {name}"),
    });
    view.intel.front = crate::intel::model::popups::Front::Debug;
    if let Some(live) = view.debug.live.as_mut() {
        live.hidden = false;
        live.phase = Phase::Stopped {
            frames,
            selected: shown,
            vars,
            exception,
        };
    }
    view.debug.tree.forget_children();
    super::inspect::ask_children(view);
    open_selected(view, window, cx);
    if let Some(said) = super::bb_panel::stale::said_at_a_stop(view) {
        view.status = Some(said);
    }
}

/// A picked frame's variables, kept only if that frame is still picked.
fn variables(live: &mut Live, frame: i64, vars: Vec<crate::run::bb_debug::session::Var>) {
    if let Phase::Stopped {
        frames,
        selected,
        vars: shown,
        ..
    } = &mut live.phase
    {
        if frames.get(*selected).is_some_and(|f: &Frame| f.id == frame) {
            *shown = vars;
        }
    }
}

fn keep_output(output: &mut String, text: &str) {
    output.push_str(text);
    let extra: usize = output.chars().count().saturating_sub(OUTPUT_CAP);
    if extra > 0 {
        *output = output.chars().skip(extra).collect();
    }
}

/// A call-stack row was clicked: show its source and its variables.
pub(crate) fn select_frame(
    view: &mut ExplorerView,
    index: usize,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) {
    let Some(live): Option<&mut Live> = view.debug.live.as_mut() else {
        return;
    };
    let (frames, selected): (&mut Vec<Frame>, &mut usize) = match &mut live.phase {
        Phase::Stopped {
            frames, selected, ..
        } => (frames, selected),
        Phase::Building | Phase::Running => return,
    };
    let Some(frame): Option<&Frame> = frames.get(index).filter(|f: &&Frame| f.path.is_some())
    else {
        return;
    };
    let id: i64 = frame.id;
    *selected = index;
    live.send(Command::Frame(id));
    open_selected(view, window, cx);
}

/// Open the picked frame's file at its line.
fn open_selected(view: &mut ExplorerView, window: &mut Window, cx: &mut Context<ExplorerView>) {
    let Some((path, line)): Option<(PathBuf, usize)> = stopped_at(view) else {
        return;
    };
    let at: bb_text::LspPoint = bb_text::LspPoint {
        line: u32::try_from(line).unwrap_or(u32::MAX),
        character: 0,
    };
    // A stop in another file is a place Back returns from (BB-BUG-067).
    if view
        .tabs
        .active_tab()
        .is_some_and(|tab: &crate::editor::Tab| tab.path != path)
    {
        view.tabs.leave_here();
    }
    crate::intel::glue::goto_point(view, &path, at, window, cx);
}

/// The paused frame's file and 0-based line, for the editor's highlight.
pub(crate) fn stopped_at(view: &ExplorerView) -> Option<(PathBuf, usize)> {
    let (frames, selected): (&Vec<Frame>, &usize) = match &view.debug.live.as_ref()?.phase {
        Phase::Stopped {
            frames, selected, ..
        } => (frames, selected),
        Phase::Building | Phase::Running => return None,
    };
    let frame: &Frame = frames.get(*selected)?;
    Some((frame.path.clone()?, frame.line))
}

/// One line for readback logs: the phase, frames as `name:line` (1-based)
/// and the variables.
pub(crate) fn describe(view: &ExplorerView) -> String {
    let Some(live): Option<&Live> = view.debug.live.as_ref() else {
        return String::from("session=none");
    };
    match &live.phase {
        Phase::Building => String::from("session=building"),
        Phase::Running => String::from("session=running"),
        Phase::Stopped {
            frames,
            selected,
            vars,
            exception,
        } => {
            let stack: Vec<String> = frames
                .iter()
                .map(|f: &Frame| format!("{}:{}", f.name, f.line.saturating_add(1)))
                .collect();
            let values: Vec<String> = vars
                .iter()
                .map(|v: &Var| format!("{}={}", v.name, v.value))
                .collect();
            format!(
                "session=paused selected={selected} exception={exception:?} frames={stack:?} vars={values:?}"
            )
        }
    }
}

/// Output lines shown while the program runs.
const TAIL: usize = 12;

/// The program's last output lines, while it builds or runs.
pub(super) fn output(live: &Live, theme: Theme) -> AnyElement {
    let lines: Vec<&str> = live.output.lines().collect();
    let tail: &[&str] = lines
        .get(lines.len().saturating_sub(TAIL)..)
        .unwrap_or_default();
    div()
        .px_2()
        .flex()
        .flex_col()
        .text_color(color(theme.text_dim))
        .children(
            tail.iter()
                .map(|line: &&str| one_line(18.0).child((*line).to_owned())),
        )
        .into_any_element()
}
