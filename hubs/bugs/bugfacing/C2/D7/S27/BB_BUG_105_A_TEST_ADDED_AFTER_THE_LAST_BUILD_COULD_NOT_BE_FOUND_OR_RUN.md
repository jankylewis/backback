# BB-BUG-105 — A test added after the last build could not be found or run

id: BB-BUG-105
family: TST
status: FIXED
date: 2026-12-14
signature: Tests filter `66855` or a test's name: `No test source holds "66855"` while the editor's search finds `[AdoCase(66855)]`; a right-click in the test opens no Run / Debug
source: headmate report 2026-12-14 (MbTx, branch `review/inpdfsearch-precompute-mm`, `_MbDesktop (0 / 0 / 0 / 370)`)
observed: `MbDesktop.dll` built 10:16, the branch checked out 10:38; the DLL has no `InPdfSearchPrecomputedSpec`
cause: the rows, the filter and the editor's menu all read the listed assembly; a list from an older build has no new test, and the search's message blamed the sources
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

Switch to a branch that adds a spec, do not build, search its case id or
name in the Tests panel, or right-click in it. Blocked the headmate's work
(moved to Rider). Readback 2026-12-14 (release build, `--no-write`, scratch copy of MbTx, a spec
touched and renamed after the build): `bb_tests_state stale=1`; filter 66855 +
Enter: `"66855" is in InPdfSearchPrecomputedSpec.Regr_..._New, but the last build has
no such test`. On the real MbTx (rebuilt by Rider 11:43): `stale=0`, correct.
