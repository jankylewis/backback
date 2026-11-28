# BB-UIX-027 — fix

id: BB-UIX-027
family: UIX
status: OBSERVED
source: branch `bbeod-44-tests-filter`

## Fix

Keep the label fixed and put the query and caret in a bounded horizontal
scroll viewport. Scroll the caret into view on a filter click or key edit.
The right-docked window test checks bounds and typing; removing the scroll
causes its caret assertion to fail. The reported inability to click the row
has not been reproduced.
