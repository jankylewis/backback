# BB-BUG-099 — fix

id: BB-BUG-099
family: UIX
status: FIXED
source: branch `bbeod-47-apex-not-restored`

## Change and proof

A project row shows its counts (passed / failed / skipped / not run) only
when the project holds listed tests. A row that was never listed, is listing
or failed to list shows its name alone.
`a_project_that_was_never_listed_shows_no_counts` was red with the old label
(`▸ Tests (0 / 0 / 0 / 0)`) and passes now; it also checks a listed project
still shows `(0 / 0 / 0 / 4)`.

## Lesson

A zero on screen is a claim. Do not print a count before the thing was counted.
