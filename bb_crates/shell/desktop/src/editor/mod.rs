pub(crate) mod bb_tabs;
mod input;
mod prompt;
mod view;

#[cfg(test)]
pub(crate) use view::pane_tests;
pub(crate) use view::test_marks::code_menu;

pub(crate) use bb_tabs::tab::untitled::{on_new_file, NewFile};
pub(crate) use bb_tabs::{
    apply_tab_menu, on_tab_actions, tab_bindings, tab_menu_item, TabMenuItem,
};
pub(crate) use bb_tabs::{
    go, go_back, go_forward, open_failed, FileMode, GoBack, GoForward, Tab, TabError, TabEvent,
    Tabs,
};
pub(crate) use bb_tabs::{Group, MAX_GROUPS};
pub(crate) use input::handle_key;
pub(crate) use input::link;
pub(crate) use prompt::{AfterClose, CloseWorkspace, Quit};
pub(crate) use view::bb_scrollbar::{panel_bar, PanelBar};
pub(crate) use view::wrap;
pub(crate) use view::{
    build, current_branch, editor_area, handle, head_state, layout_panes, panes, rendered,
    status_bar, title_bar, Columns, Edge, Lines, TitleDrag, CARET_W, HANDLE_PX,
};

/// The window's middle: the tool window, when one shows, beside the editor
/// column (the panes, the strips under them).
pub(crate) fn middle(
    view: &mut crate::ExplorerView,
    under: Vec<gpui::AnyElement>,
    window: &gpui::Window,
    cx: &mut gpui::Context<crate::ExplorerView>,
) -> gpui::Div {
    use gpui::{prelude::FluentBuilder, ParentElement, Styled};
    let fonts: bb_ui::Typography = crate::settings::typography(cx);
    let right: bool = fonts.panel_right;
    let side: Option<gpui::Div> = if fonts.beside_editor() {
        crate::navigation::side_panel(view, window, cx).map(|panel: gpui::AnyElement| {
            let place: gpui::Div = gpui::div().w(gpui::px(view.panel_width));
            place.flex_none().h_full().child(panel)
        })
    } else {
        None
    };
    let edge: Option<gpui::AnyElement> = side
        .is_some()
        .then(|| gpui::IntoElement::into_any_element(crate::panel::resize_edge(view.theme, cx)));
    let column: gpui::Div = gpui::div()
        .flex_1()
        .min_w(gpui::px(0.0))
        .overflow_hidden()
        .h_full()
        .flex()
        .flex_col()
        .child(panes(view, cx))
        .children(under);
    gpui::div()
        .flex_1()
        .min_h(gpui::px(0.0))
        .flex()
        .when(right, Styled::flex_row_reverse)
        .children(side)
        .children(edge)
        .child(column)
}

/// The window's foot: the status bar, across the whole window.
pub(crate) fn foot(
    view: &crate::ExplorerView,
    status: &str,
    cx: &mut gpui::Context<crate::ExplorerView>,
) -> impl gpui::IntoElement {
    let stopped: bool = view.intel.status == crate::intel::model::LoadStatus::Stopped;
    let pane: bool = crate::settings::typography(cx).shown.output;
    let run: Option<gpui::AnyElement> = crate::tests_panel::said::line(view, cx);
    status_bar((run, said(view, pane)), status, stopped, view.theme, cx)
}

/// What the status bar says: the window's last word, else, with the output
/// pane off, what TESTS would say there (BB-FEAT-128).
pub(crate) fn said(view: &crate::ExplorerView, pane: bool) -> Option<&str> {
    let tests: Option<&str> = view.tests.message.as_deref();
    // Not twice: the run's own part says its error (BB-BUG-117).
    let told: &str = (view.tests.live.last.as_ref())
        .map_or("", |l: &crate::tests_panel::ended::Ended| l.why.as_str());
    view.status
        .as_deref()
        .or(tests.filter(|text: &&str| !pane && (told.is_empty() || !text.contains(told))))
}

/// How often open files are checked against the disk (BB-BUG-035).
const DISK_CHECK: std::time::Duration = std::time::Duration::from_secs(2);

/// Every [`DISK_CHECK`], take the disk's text into each tab whose file
/// changed and that holds no unsaved edits, and new or removed files into
/// the Explorer, as VS Code does. Stops when the window goes.
pub(crate) fn watch_disk(window: &mut gpui::Window, cx: &mut gpui::Context<crate::ExplorerView>) {
    cx.spawn_in(
        window,
        async move |view: gpui::WeakEntity<crate::ExplorerView>,
                    cx: &mut gpui::AsyncWindowContext| loop {
            cx.background_executor().timer(DISK_CHECK).await;
            let alive: gpui::Result<()> = view.update_in(
                cx,
                |v: &mut crate::ExplorerView,
                 window: &mut gpui::Window,
                 cx: &mut gpui::Context<crate::ExplorerView>| {
                    reload_changed(v, window, cx);
                    crate::launch::open::reload::follow_git(v, window, cx);
                },
            );
            if alive.is_err() {
                return;
            }
        },
    )
    .detach();
}

/// Reload the changed clean tabs; reparse them and repaint.
pub(crate) fn reload_changed(
    view: &mut crate::ExplorerView,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<crate::ExplorerView>,
) {
    let mut reloaded: Vec<std::path::PathBuf> = Vec::new();
    for tab in view.tabs.items_mut() {
        // An unreadable file keeps the buffer; the next save says why.
        if tab.document.reload_if_changed().unwrap_or(false) {
            tab.sync_edits();
            reloaded.push(tab.path.clone());
        }
    }
    for path in &reloaded {
        input::schedule_parse(view, path.clone(), window, cx);
    }
    if refresh_tree(view) || !reloaded.is_empty() {
        cx.notify();
    }
}

/// Take outside changes into the Explorer (BB-BUG-037); the selection
/// stays on its path. Returns whether the tree changed.
fn refresh_tree(view: &mut crate::ExplorerView) -> bool {
    let selected: Option<std::path::PathBuf> = view
        .tree
        .visible()
        .get(view.selected)
        .map(|(_, entry): &(usize, &bb_explorer::Entry)| entry.path().to_path_buf());
    if !view.tree.refresh().unwrap_or(false) {
        return false;
    }
    let rows: Vec<(usize, &bb_explorer::Entry)> = view.tree.visible();
    view.selected = selected
        .and_then(|path: std::path::PathBuf| {
            rows.iter()
                .position(|(_, entry): &(usize, &bb_explorer::Entry)| entry.path() == path)
        })
        .unwrap_or(view.selected)
        .min(rows.len().saturating_sub(1));
    true
}
