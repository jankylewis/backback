# BB-BUG-097 — fix

id: BB-BUG-097
family: UIX
status: OBSERVED
source: branch `bbeod-44-tests-filter`

## Change and proof

The Tests filter keeps its label in place and scrolls its query horizontally
to show the caret after a click or edit. The row clips to the panel.
`a_long_right_docked_tests_filter_keeps_the_edit_visible` was red on the
old layout: query text 1857 px wide in a 300 px panel. It passed after the
change, checking the caret inside the query viewport and a typed key in the
filter. Removing horizontal scroll made it red again: caret x=3493, query
viewport x=1691..1912. Live readback and the full gate are recorded in the
BBEOD44 READY evidence when available.
