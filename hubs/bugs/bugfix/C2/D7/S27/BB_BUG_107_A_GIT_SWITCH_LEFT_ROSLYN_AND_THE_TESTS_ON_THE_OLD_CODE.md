# BB-BUG-107 — fix

id: BB-BUG-107
family: LSP
status: FIXED
source: branch `feat/explorer-search`

## Change and proof

Each 2 s disk check reads git's `HEAD` and the commit it stands on
(`head_state`: worktrees and `packed-refs` too). When it moved, the project
reloads: tabs and the Explorer take the disk, Roslyn starts again (dropping
the link ends the old server; a server number drops its late events), and
TESTS lists again, keeping its filter text; a running test keeps its list.
C# > Reload Project does the same by hand. Tests:
`the_head_state_follows_switches_pulls_and_packed_branches` (unit),
`a_branch_switch_restarts_roslyn_and_lists_the_tests_again` (window).
Mutations red: no reload on a move; the old server's late event applied.

## Lesson

State built from the code (a server's workspace, a test list) needs a
trigger for "the code changed under me", not only for file edits.
