# BB-BUG-115 — fix

id: BB-BUG-115
family: UIX
status: FIXED
source: branch `fix/debug-hover-usages`

## Change and proof

`IntelModel::front` holds what was asked for last, and the panel draws that.
Results and Problems come to the front when asked for; Debug does on a start
or a pause. A `Debug` button in the results and a `Results` button in Debug
switch. Three window tests in `bb_debug/view/tests/results.rs`; all three
fail with the old order put back.

## Lesson

Two panels in one place need a rule for which is in front, and a way back to
the other.
