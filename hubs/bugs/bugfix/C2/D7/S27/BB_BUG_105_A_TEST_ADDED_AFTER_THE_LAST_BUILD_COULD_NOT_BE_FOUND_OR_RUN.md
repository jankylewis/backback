# BB-BUG-105 — fix

id: BB-BUG-105
family: TST
status: FIXED
source: branch `fix/stale-list`

## Change and proof

A listed project keeps its assembly; when a `.cs` file under it is newer
(on open, expand, search, after a list), a row under the project says
`Build · sources changed since the last build`; Build builds, then lists
again (`--no-write` refuses). The search names the test the build lacks
(`"x" is in Class.Method, but the last build has no such test`) instead
of `No test source holds`. A right-click in such a test says the same in
the status bar and opens the Tests panel.
Tests: `sources_newer_than_the_build_mark_the_project_out_of_date` (unit),
`a_test_missing_from_the_last_build_is_named_and_offers_a_build`,
`a_right_click_on_a_test_missing_from_the_build_says_why` (window).
Mutations red: no newer source seen; no status on right-click.

## Lesson

A list read from a build is a snapshot: say when it is older than the code,
and never word "not in the build" as "not in the source".
