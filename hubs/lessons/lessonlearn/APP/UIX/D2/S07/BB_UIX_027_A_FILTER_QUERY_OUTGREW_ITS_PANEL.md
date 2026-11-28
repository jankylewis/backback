# BB-UIX-027 — lesson

id: BB-UIX-027
family: UIX
status: OBSERVED
source: BBEOD44 window test and fleet screenshot

## What changed the diagnosis

The docked-right click path passed on the old code, even with an editor tab
and a long status. Measuring the query child showed its end outside the
panel. A visible caret is a separate condition from a successful key event.

## Rule

For long editable text, test both the stored value and the visible caret's
bounds against the input viewport. Keep an unproven click report explicit.
