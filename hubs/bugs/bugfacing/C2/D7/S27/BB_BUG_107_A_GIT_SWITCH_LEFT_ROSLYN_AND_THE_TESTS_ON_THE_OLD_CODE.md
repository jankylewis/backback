# BB-BUG-107 — A git switch left Roslyn and the tests on the old code

id: BB-BUG-107
family: LSP
status: FIXED
date: 2026-12-16
signature: after a branch switch or a pull, the editor and TESTS look broken until backback restarts
source: headmate report 2026-12-15 (MbTx, branch switch under an open window)
observed: TESTS showed only an old search message under `_MbDesktop`; a restart fixed it
cause: the 2 s disk check reloaded tabs and the Explorer only; Roslyn and the test list kept the old code
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

Open a solution, switch its branch (or pull) in a terminal, come back: code
intelligence and TESTS still show the old branch. Quit and start again: right.
