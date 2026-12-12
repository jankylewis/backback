//! The theme: follow macOS light or dark, or the one picked in Settings or
//! by the View menu's toggle; the pick is saved with the settings.

use crate::ExplorerView;
use bb_ui::bb_theme::{Theme, ThemeId, ThemeKind};
use gpui::{App, Window, WindowAppearance};

#[derive(Clone, Debug, PartialEq, Default, gpui::Action)]
#[action(namespace = backback)]
pub(crate) struct ToggleTheme;

#[derive(Clone, Debug, PartialEq, Default, gpui::Action)]
#[action(namespace = backback)]
pub(crate) struct FollowAppearance;

pub(crate) fn resolved_theme(
    picked: Option<ThemeId>,
    appearance: Option<WindowAppearance>,
) -> Theme {
    if let Some(id) = picked {
        return id.theme();
    }
    let system_kind: Option<ThemeKind> = appearance.map(|value: WindowAppearance| match value {
        WindowAppearance::Light | WindowAppearance::VibrantLight => ThemeKind::Light,
        WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeKind::Dark,
    });
    Theme::for_kind(system_kind)
}

/// The theme `window` draws with now: the saved pick, else macOS's.
pub(crate) fn current(window: &Window, cx: &App) -> Theme {
    resolved_theme(
        crate::settings::typography(cx).theme,
        Some(window.appearance()),
    )
}

/// The app-wide macOS appearance for a pick (title bar, menus, popups):
/// a light theme asks for light, a dark one for dark, none follows macOS.
pub(crate) fn appearance_for(picked: Option<ThemeId>) -> Option<WindowAppearance> {
    picked.map(|id: ThemeId| match id.theme().kind {
        ThemeKind::Light => WindowAppearance::Light,
        ThemeKind::Dark => WindowAppearance::Dark,
    })
}

pub(crate) fn install_appearance_observer(
    window: &Window,
    view: &gpui::Entity<ExplorerView>,
    cx: &mut App,
) {
    let weak: gpui::WeakEntity<ExplorerView> = view.downgrade();
    let subscription: gpui::Subscription =
        window.observe_window_appearance(move |window: &mut Window, cx: &mut App| {
            weak.update(
                cx,
                |state: &mut ExplorerView, cx: &mut gpui::Context<ExplorerView>| {
                    state.theme = current(window, cx);
                    cx.notify();
                },
            )
            .ok();
        });
    view.update(
        cx,
        |state: &mut ExplorerView, _: &mut gpui::Context<ExplorerView>| {
            state.appearance_subscription = Some(subscription);
        },
    );
}

impl ExplorerView {
    pub(crate) fn toggle_theme(
        &mut self,
        _: &ToggleTheme,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let next: ThemeKind = match self.theme.kind {
            ThemeKind::Dark => ThemeKind::Light,
            ThemeKind::Light => ThemeKind::Dark,
        };
        crate::settings::pick_theme(cx, Some(ThemeId::own(next)));
        self.theme = current(window, cx);
        cx.notify();
    }

    pub(crate) fn follow_appearance(
        &mut self,
        _: &FollowAppearance,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        crate::settings::pick_theme(cx, None);
        self.theme = current(window, cx);
        cx.notify();
    }
}

/// A theme colour as GPUI paints it.
pub(crate) fn color(value: bb_ui::Rgb) -> gpui::Rgba {
    let packed: u32 = (u32::from(value.r) << 16) | (u32::from(value.g) << 8) | u32::from(value.b);
    gpui::rgb(packed)
}
