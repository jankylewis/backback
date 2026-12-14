# BB-BUG-104 — A typed filter hid its text and the open project showed nothing

id: BB-BUG-104
family: UIX
status: FIXED
date: 2026-12-14
signature: Tests panel `Filter: (Enter: search every project` with no typed text visible; `_MbDesktop (1 / 0 / 0 / 369)` open with no row under it
source: headmate report 2026-12-14 (screenshots: MbTx Tests panel, filter 67465, the test shows only after Enter)
source: `bb_crates/shell/desktop/src/bb_explorer/panels/tests_panel/view/bb_controls.rs` (`filter_query`)
observed: the filter text box had width 0 px while the hint showed; a typed, unsearched case id matches no test name, so the open project drew no row
cause: the text box was `flex_1` (basis 0) next to a hint at full width; an empty match list drew nothing
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

With a project not listed yet, type an ADO case id in the Tests filter: the
text hides behind the hint and the open project shows no row until Enter.
Not checked: the installed app on MbTx after the fix (readback after install).
