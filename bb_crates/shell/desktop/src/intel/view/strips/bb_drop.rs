//! Dragging a pane by its title (BB-FEAT-129): onto a half of a pane in a
//! strip, to sit on that side of it, or onto the editor, to go back to its
//! own place. A place that cannot take the pane does not light up, and a
//! drop there changes nothing. (It is not `can_drop`: GPUI then ends the
//! drag without a redraw, and the ghost stays on the screen.)

use bb_ui::bb_theme::Theme;
use bb_ui::{Half, Pane, Strips, Typography};
use gpui::{div, prelude::*, px, relative, App, Context, Render, StyleRefinement, Window};

use crate::{color, ExplorerView};

/// A pane being dragged.
struct DraggedPane(Pane);

/// The most characters of a pane's name its ghost shows.
const GHOST_CHARS: usize = 40;

/// The ghost under the pointer while a tab, or a pane by its title, drags.
pub(crate) struct DragGhost {
    name: String,
    theme: Theme,
    held: gpui::Point<gpui::Pixels>,
}

/// `held` is where in the dragged element the press was: the ghost is drawn
/// from that element's corner, so without it a wide title's would be far off.
pub(crate) fn ghost(
    name: String,
    theme: Theme,
    held: gpui::Point<gpui::Pixels>,
    cx: &mut gpui::App,
) -> gpui::Entity<DragGhost> {
    cx.new(|_: &mut Context<DragGhost>| DragGhost { name, theme, held })
}

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme: Theme = self.theme;
        let name: gpui::Div = div()
            .debug_selector(|| "drag-ghost".to_owned())
            .px_2()
            .py_1()
            .bg(color(theme.overlay))
            .text_color(color(theme.text));
        let place: gpui::Div = div().pl(self.held.x).pt(self.held.y);
        place.child(name.child(self.name.clone()))
    }
}

/// Make a title row drag its pane; a ghost of `name` follows the pointer.
pub(crate) fn grip(
    title: gpui::Div,
    pane: Pane,
    name: &str,
    theme: Theme,
) -> gpui::Stateful<gpui::Div> {
    let name: String = name.chars().take(GHOST_CHARS).collect();
    title
        .id(format!("grip-{}", pane.key()))
        .debug_selector(move || format!("grip-{}", pane.key()))
        .cursor_grab()
        .on_drag(
            DraggedPane(pane),
            move |_: &DraggedPane, at: gpui::Point<gpui::Pixels>, _: &mut Window, cx: &mut App| {
                ghost(name.clone(), theme, at, cx)
            },
        )
}

/// While something drags, the two halves of `target` take a pane, if the
/// strip has room for it.
pub(super) fn halves(
    view: &ExplorerView,
    target: Pane,
    fonts: &Typography,
    cx: &mut Context<ExplorerView>,
) -> Vec<gpui::Stateful<gpui::Div>> {
    if !cx.has_active_drag() {
        return Vec::new();
    }
    [Half::Left, Half::Right]
        .into_iter()
        .map(|half: Half| zone(target, half, (view.theme, fonts.strips), cx))
        .collect()
}

/// One half of `target`.
fn zone(
    target: Pane,
    half: Half,
    (theme, strips): (Theme, Strips),
    cx: &mut Context<ExplorerView>,
) -> gpui::Stateful<gpui::Div> {
    let side: &'static str = match half {
        Half::Left => "left",
        Half::Right => "right",
    };
    let place: gpui::Div = div().absolute().top_0().bottom_0().w(relative(0.5));
    match half {
        Half::Left => place.left_0(),
        Half::Right => place.right_0(),
    }
    .id(format!("strip-drop-{}-{side}", target.key()))
    .debug_selector(move || format!("strip-drop-{}-{side}", target.key()))
    .drag_over::<DraggedPane>(
        move |style: StyleRefinement, dragged: &DraggedPane, _: &mut Window, _: &mut App| {
            if strips.takes(dragged.0, target) {
                style.bg(tint(theme))
            } else {
                style
            }
        },
    )
    .on_drop(cx.listener(
        move |view: &mut ExplorerView,
              dragged: &DraggedPane,
              _: &mut Window,
              cx: &mut Context<ExplorerView>| {
            let pane: Pane = dragged.0;
            let mut after: Strips = strips;
            after.put_beside(pane, target, half);
            if after.owner_of(pane) != strips.owner_of(pane) {
                let owner: Pane = after.owner_of(pane);
                view.lines.strip_shares.even(after.panes_of(owner));
            }
            save(after, cx);
        },
    ))
}

/// While something drags, the editor takes a pane out of a shared strip; the
/// place the pane goes back to lights up.
pub(crate) fn apart_zone(
    view: &ExplorerView,
    cx: &mut Context<ExplorerView>,
) -> Option<gpui::Stateful<gpui::Div>> {
    if !cx.has_active_drag() {
        return None;
    }
    let fonts: Typography = crate::settings::typography(cx);
    let (strips, right, wide): (Strips, bool, f32) =
        (fonts.strips, fonts.panel_right, view.panel_width);
    let theme: Theme = view.theme;
    let zone: gpui::Stateful<gpui::Div> = div()
        .absolute()
        .size_full()
        .id("strip-drop-editor")
        .debug_selector(|| "strip-drop-editor".to_owned())
        .drag_over::<DraggedPane>(
            move |style: StyleRefinement, dragged: &DraggedPane, _: &mut Window, _: &mut App| {
                if strips.alone(dragged.0) {
                    return style;
                }
                let style: StyleRefinement = style.border_color(tint(theme));
                match (dragged.0, right) {
                    (Pane::Explorer, true) => style.border_r(px(wide)),
                    (Pane::Explorer, false) => style.border_l(px(wide)),
                    (Pane::Results | Pane::Terminal | Pane::Output, _) => style.border_b(px(80.0)),
                }
            },
        )
        .on_drop(cx.listener(
            move |_: &mut ExplorerView,
                  dragged: &DraggedPane,
                  _: &mut Window,
                  cx: &mut Context<ExplorerView>| {
                let mut after: Strips = strips;
                after.put_apart(dragged.0);
                save(after, cx);
            },
        ));
    Some(zone)
}

/// The colour over a place that takes the drop, as the editor's for a tab.
fn tint(theme: Theme) -> gpui::Rgba {
    gpui::Rgba {
        a: 0.25,
        ..color(theme.accent)
    }
}

/// Keep a changed layout.
fn save(strips: Strips, cx: &mut Context<ExplorerView>) {
    if strips != crate::settings::typography(cx).strips {
        crate::settings::update_with(cx, |fonts: &mut Typography| fonts.strips = strips);
    }
}
