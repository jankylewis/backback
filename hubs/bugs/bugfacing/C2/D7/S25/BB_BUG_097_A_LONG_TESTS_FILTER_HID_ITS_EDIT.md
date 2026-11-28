# BB-BUG-097 — A long Tests filter hid its edit

id: BB-BUG-097
family: UIX
status: OBSERVED
date: 2026-11-26
signature: Tests Filter cannot be clicked or edited with the side panel docked right
source: fleet evidence `BBEOD44_NOTES.md` and `BBEOD44_TESTS_FILTER_NOT_EDITABLE_2026-11-26.png`
source: `bb_crates/shell/desktop/src/bb_explorer/panels/tests_panel/view/rows/window_tests/filter.rs`
observed: the long filter text measured 1857 px inside a 300 px right-docked panel; its end and caret were offscreen
cause: BB-UIX-027 for the invisible edit; the reported click failure itself remains unproven
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

Dock Tests right, enter a long filter, press Enter, then click Filter and type.
The screenshot showed no caret. The window test reproduced the text overflow,
and a click near the left of the row still appended a key on the old code.
The live worktree window could not be observed by the desktop controller.
