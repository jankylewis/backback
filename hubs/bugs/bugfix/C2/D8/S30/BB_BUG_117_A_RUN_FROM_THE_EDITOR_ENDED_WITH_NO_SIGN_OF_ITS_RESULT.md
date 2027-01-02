# BB-BUG-117 — fix

id: BB-BUG-117
family: UIX
status: FIXED
source: branch `feat/run-result`

## Change and proof

`runner::ended` keeps how the last run ended and `runner::said` draws it in
the status bar: the seconds and the step while it runs, then the verdict,
time, test and first error line until the next run or debug session. A click
opens TESTS at the test. The gutter's ▶ takes the last verdict. A run with a
test that gave no result is red. Tests: `play::bb_ended` (every way a run
ends; the click among 200 tests, folded and filtered out; the gutter) and
the debugged test's in `bb_panel/tests.rs`.

## Lesson

What an action started must say its end where the action was started, not
only in the panel that owns it.
