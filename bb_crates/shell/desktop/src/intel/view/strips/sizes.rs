//! How high a strip is, and how wide each pane in it.

use bb_ui::{Pane, Typography};
use gpui::Window;

use crate::editor::HANDLE_PX;
use crate::ExplorerView;

/// Each pane's part of its strip's width: equal, until a line between two
/// panes is dragged.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shares {
    results: f32,
    terminal: f32,
    output: f32,
    explorer: f32,
}

impl Default for Shares {
    fn default() -> Self {
        Self {
            results: 1.0,
            terminal: 1.0,
            output: 1.0,
            explorer: 1.0,
        }
    }
}

impl Shares {
    fn of(&self, pane: Pane) -> f32 {
        match pane {
            Pane::Results => self.results,
            Pane::Terminal => self.terminal,
            Pane::Output => self.output,
            Pane::Explorer => self.explorer,
        }
    }

    fn set(&mut self, pane: Pane, share: f32) {
        match pane {
            Pane::Results => self.results = share,
            Pane::Terminal => self.terminal = share,
            Pane::Output => self.output = share,
            Pane::Explorer => self.explorer = share,
        }
    }

    /// The same width for each of `panes`.
    pub(super) fn even(&mut self, panes: impl Iterator<Item = Pane>) {
        for pane in panes {
            self.set(pane, 1.0);
        }
    }

    /// `left` takes `part` of the room it has together with `right`.
    pub(crate) fn split(&mut self, (left, right): (Pane, Pane), part: f32) {
        let both: f32 = self.of(left) + self.of(right);
        self.set(left, both * part);
        self.set(right, both * (1.0 - part));
    }
}

/// Whether `pane` has something to show; a hidden one gives its room to the
/// others in its strip and keeps its place there.
fn shows(view: &ExplorerView, pane: Pane, fonts: &Typography) -> bool {
    match pane {
        Pane::Results => super::super::panels::shows(view),
        Pane::Terminal => view.terminal.shows(),
        Pane::Output => fonts.shown.output && view.tests.has_output(),
        Pane::Explorer => fonts.shown.tool_window(),
    }
}

/// The width of `pane` in its strip.
pub(crate) fn width(view: &ExplorerView, pane: Pane, window: &Window, fonts: &Typography) -> f32 {
    let owner: Pane = fonts.strips.owner_of(pane);
    let panes: Vec<Pane> = fonts
        .strips
        .panes_of(owner)
        .filter(|other: &Pane| *other == pane || shows(view, *other, fonts))
        .collect();
    let whole: f32 = match owner {
        Pane::Output => f32::from(window.viewport_size().width),
        Pane::Results | Pane::Terminal | Pane::Explorer => {
            crate::editor::editor_area(view, window, fonts)
        }
    };
    let lines: f32 = panes.iter().skip(1).map(|_: &Pane| HANDLE_PX).sum();
    let room: f32 = (whole - lines).max(0.0);
    let shares: &Shares = &view.lines.strip_shares;
    let all: f32 = panes.iter().map(|pane: &Pane| shares.of(*pane)).sum();
    let part: &dyn Fn(f32) -> f32 = &|share: f32| (room * share / all).floor();
    match panes.split_last() {
        // The last pane takes what is left of the whole pixels.
        Some((last, rest)) if *last == pane => {
            room - rest
                .iter()
                .map(|other: &Pane| part(shares.of(*other)))
                .sum::<f32>()
        }
        Some(_) | None => part(shares.of(pane)),
    }
}

/// The height of a pane's title row: its line of text, at least 22 px.
fn title_height(fonts: &Typography) -> f32 {
    // GPUI's own line height, as every title is drawn with.
    super::super::TITLE_PX.max((fonts.size() * 1.618_034).round())
}

/// The height of `owner`'s strip, its top edge included.
pub(super) fn height(view: &ExplorerView, owner: Pane, window: &Window, fonts: &Typography) -> f32 {
    match owner {
        Pane::Results | Pane::Explorer => view.lines.bottom_px,
        Pane::Terminal => view.lines.terminal_px,
        // The dragged height is the text's, so a failure has that to read.
        Pane::Output => view.lines.output_px(window) + title_height(fonts) + HANDLE_PX,
    }
}

/// The room under the title of `pane`, in the strip it is in.
pub(crate) fn body_height(
    view: &ExplorerView,
    pane: Pane,
    window: &Window,
    fonts: &Typography,
) -> f32 {
    let owner: Pane = fonts.strips.owner_of(pane);
    height(view, owner, window, fonts) - HANDLE_PX - title_height(fonts)
}
