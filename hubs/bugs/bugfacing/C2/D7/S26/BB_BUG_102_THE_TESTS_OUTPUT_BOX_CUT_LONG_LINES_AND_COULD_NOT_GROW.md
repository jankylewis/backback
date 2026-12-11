# BB-BUG-102 — The Tests output box cut long lines and could not grow

id: BB-BUG-102
family: UIX
status: FIXED
date: 2026-12-11
signature: Tests panel failure text (`63075 ms Apex.ApexTimeoutException ...`) cut at the panel's right edge; the box is a few lines high and cannot be resized, scrolled sideways or opened elsewhere
source: headmate report 2026-12-11 (screenshots: NMC solution, RLS data API spec failure under the TESTS tree)
source: `bb_crates/shell/desktop/src/bb_explorer/panels/tests_panel/view/detail.rs` (`detail`)
observed: the box was `.h(px(120.0))` with `.overflow_y_scroll()` only; its lines kept one row each (`whitespace_nowrap`), so a long message or frame was clipped
cause: a fixed-height box that scrolled only up and down, with no handle and no way to open its text in a tab
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

Run a test that fails with a long message; the panel shows its first part
only. Not checked: the installed app on the real NMC solution after the fix.
