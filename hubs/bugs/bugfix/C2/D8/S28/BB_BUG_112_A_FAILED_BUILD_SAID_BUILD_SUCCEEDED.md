# BB-BUG-112 — fix

id: BB-BUG-112
family: UIX
status: FIXED
source: branch `feat/pane-split`

## Change and proof

An error without a line is listed at the top of its file. A build that ends
with an error and names none shows its last printed line as the reason, never
a success. Red first: `an_error_without_a_line_counts` and
`a_failed_build_never_reads_as_a_success`.

## Lesson

The exit code says whether a tool worked; its text only says why.
