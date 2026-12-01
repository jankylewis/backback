# BB-BUG-099 — A project never listed showed zero tests

id: BB-BUG-099
family: UIX
status: FIXED
date: 2026-12-01
signature: Tests panel rows read `Name (0 / 0 / 0 / 0)` for every project; headmate: "no tests discovered"
source: headmate report 2026-12-01 (screenshot: MbTx Tests panel, MbCore and the `.Tests` projects folded)
source: `bb_crates/shell/desktop/src/bb_explorer/panels/tests_panel/view/rows/mod.rs`
observed: `toggle_project` lists a project's tests on its first open; a folded project has no specs yet and its row printed four zeros
cause: the row printed the counts of an empty model; "not listed yet" and "listed, none found" looked the same
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

Open a solution with many test projects and open Tests. Every folded row
showed `(0 / 0 / 0 / 0)`. Not checked on the installed app before the fix:
whether the folded MbTx projects list their tests when opened.
