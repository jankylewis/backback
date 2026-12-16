# BB-BUG-108 — fix

id: BB-BUG-108
family: TST
status: FIXED
source: branch `fix/menu-unlisted`

## Change and proof

The parser keeps each test's namespace (block or file-scoped). A right-click
in a test, and the gutter ▶, use the listed test, else the source's
`namespace.class.method` with the nearest `.csproj` above the file; the menu
opens at once and the side panel stays. Run builds first (the default), so a
test newer than the last build runs too; this replaces BB-BUG-105's "Build it"
status. A result for a test the project never listed is kept and the project
is listed (no build) after the run; the list keeps the result.
Tests: `a_right_click_opens_run_and_debug_on_an_unlisted_test` (window),
`a_result_of_an_unlisted_test_is_kept_and_asks_for_a_list` (unit), namespace
cases in `an_apex_test_is_a_test_with_its_case_id_in_its_head`.
Mutations red: no source fallback; the old `record` dropping the result.

## Lesson

An editor action on code must not wait for a slower index (the test list)
when the source already names what to act on.
