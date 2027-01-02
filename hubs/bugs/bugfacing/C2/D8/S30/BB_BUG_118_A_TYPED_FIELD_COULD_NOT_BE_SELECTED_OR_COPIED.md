# BB-BUG-118 — A typed field could not be selected or copied

id: BB-BUG-118
family: UIX
status: FIXED
date: 2027-01-02
signature: in Find in Files the mouse marks nothing, Cmd+C copies nothing, and a click does not move the caret
source: headmate, screenshot, 2027-01-02
observed: the field took typed keys, arrows and Cmd+V only
cause: each typed field was a plain string with its own key code and drawing; none had a selection or took the mouse
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps

Cmd+Shift+F, type a text, drag over it, Cmd+C.

## Family

Find in Files' three fields, Go to File, Go to Symbol, Find, a file's new
name, the EXPLORER and TESTS filters, the test category, the F2 name.
