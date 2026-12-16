# BB-BUG-108 — A right-click in an unlisted test opened TESTS, not Run and Debug

id: BB-BUG-108
family: TST
status: FIXED
date: 2026-12-16
signature: right-click in a test method: no Run / Debug menu, the side panel jumps to TESTS
source: headmate report 2026-12-16 (MbTx `U3dHalfViewerView3dSpec`, `_MbDesktop` not listed)
observed: the menu came only after a TESTS search listed the project; the gutter ▶ opened TESTS too
cause: the menu needed the test in a listed project; unlisted fell back to opening the panel (BB-FEAT-084 rule)
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

Open a spec file whose project TESTS has not listed; right-click inside a
test method: no menu, EXPLORER switches to TESTS. After searching its case id
in TESTS, the same right-click shows Run / Debug.
