# BB-BUG-117 — A run from the editor ended with no sign of its result

id: BB-BUG-117
family: UIX
status: FIXED
date: 2027-01-02
signature: Run in the editor's right-click menu opens the browser, the test ends, and nothing says passed or failed
source: headmate, screenshots, 2027-01-02
observed: the result is only in TESTS, found by hand with the filter
cause: a run's state and result were drawn in TESTS and the output pane only; with EXPLORER open and the pane off, no part of the window showed them
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps

Settings > Show > Output pane Off, EXPLORER open. Right-click in a test, Run.

## Family

The gutter's Run, the Run buttons, Run failed and a debugged test, whose
result was kept and said nowhere.
