//! The strips of panes under the editor (BB-FEAT-129): the results, the
//! terminal and the output each in its own, or up to three panes side by
//! side in one, the explorers too. The output's strip lies across the
//! window; the others lie under the editor alone.

mod bb_drop;
mod sizes;
#[cfg(test)]
mod window_tests;

use bb_ui::{Pane, Typography};
use gpui::{div, prelude::*, px, AnyElement, Context, Window};

pub(crate) use bb_drop::{apart_zone, ghost, grip};
pub(crate) use sizes::{body_height, width, Shares};

use crate::editor::{handle, Edge, HANDLE_PX};
use crate::ExplorerView;

/// The strips to draw, each list from the top down.
#[derive(Default)]
pub(crate) struct Drawn {
    /// Under the editor.
    pub(crate) under: Vec<AnyElement>,
    /// Across the window, below the editor and the tool window.
    pub(crate) across: Vec<AnyElement>,
}

/// Build every strip that has something to show.
pub(crate) fn strips(
    view: &mut ExplorerView,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) -> Drawn {
    let fonts: Typography = crate::settings::typography(cx);
    let mut drawn: Drawn = Drawn::default();
    for owner in Pane::ALL {
        let into: &mut Vec<AnyElement> = match owner {
            Pane::Results | Pane::Terminal => &mut drawn.under,
            Pane::Output => &mut drawn.across,
            // Beside the editor: `editor::middle` draws it.
            Pane::Explorer => continue,
        };
        let mut panes: Vec<(Pane, AnyElement)> = Vec::new();
        for pane in fonts.strips.panes_of(owner) {
            let built: Option<AnyElement> = content(view, pane, window, cx);
            panes.extend(built.map(|built: AnyElement| (pane, built)));
        }
        if !panes.is_empty() {
            into.push(strip(view, (owner, panes), (window, &fonts), cx));
        }
    }
    drawn
}

/// What `pane` shows now, if anything; it fills the place it is given.
fn content(
    view: &mut ExplorerView,
    pane: Pane,
    window: &mut Window,
    cx: &mut Context<ExplorerView>,
) -> Option<AnyElement> {
    match pane {
        Pane::Results => {
            crate::run::bb_debug::view::keep_keys(view, window, cx);
            super::panels::bottom(view, cx)
        }
        Pane::Terminal => crate::terminal::panel(view, window, cx),
        Pane::Output => crate::tests_panel::output_pane(view, window, cx),
        Pane::Explorer => crate::navigation::side_panel(view, window, cx),
    }
}

/// One strip: its top edge, which drags its height, over its panes.
fn strip(
    view: &ExplorerView,
    (owner, panes): (Pane, Vec<(Pane, AnyElement)>),
    (window, fonts): (&Window, &Typography),
    cx: &mut Context<ExplorerView>,
) -> AnyElement {
    let last: Option<Pane> = panes.last().map(|(pane, _): &(Pane, AnyElement)| *pane);
    let mut row: gpui::Div = div().flex_1().min_h(px(0.0)).flex().overflow_hidden();
    let mut left: Option<Pane> = None;
    for (pane, content) in panes {
        if let Some(left) = left {
            let line: gpui::Stateful<gpui::Div> =
                handle(Edge::Between(left, pane), line_name(left), view.theme, cx);
            row = row.child(line.w(px(HANDLE_PX)));
        }
        let fixed: Option<f32> =
            (last != Some(pane)).then(|| sizes::width(view, pane, window, fonts));
        row = row.child(
            div()
                .debug_selector(move || format!("strip-pane-{}", pane.key()))
                .h_full()
                .min_w(px(0.0))
                .overflow_hidden()
                .map(|place: gpui::Div| match fixed {
                    Some(width) => place.w(px(width)).flex_none(),
                    None => place.flex_1(),
                })
                .child(content)
                .children(bb_drop::halves(view, pane, fonts, cx)),
        );
        left = Some(pane);
    }
    div()
        .flex_none()
        .h(px(sizes::height(view, owner, window, fonts)))
        .flex()
        .flex_col()
        .child(handle(Edge::Strip(owner), edge_name(owner), view.theme, cx).h(px(HANDLE_PX)))
        .child(row)
        .into_any_element()
}

/// The selector of the top edge of `owner`'s strip.
fn edge_name(owner: Pane) -> &'static str {
    match owner {
        Pane::Results | Pane::Explorer => "bottom-panel-edge",
        Pane::Terminal => "terminal-edge",
        Pane::Output => "test-detail-edge",
    }
}

/// The selector of the line right of `left`.
fn line_name(left: Pane) -> &'static str {
    match left {
        Pane::Results => "strip-line-results",
        Pane::Terminal => "strip-line-terminal",
        Pane::Output => "strip-line-output",
        Pane::Explorer => "strip-line-explorer",
    }
}
