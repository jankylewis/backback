# BB-BUG-113 — A long query ran out of the Find box

id: BB-BUG-113
family: UIX
status: FIXED
date: 2027-01-02
signature: a long name in Find in Files is drawn over the tabs, past the right edge of the box
source: headmate, screenshot, 2027-01-02
observed: the query line runs out of the 560-point box and the caret is out of sight
cause: the text sat in a flex row with no minimum width of 0, so one unbroken word kept its full width; nothing cut it
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps

Press Cmd+Shift+F with a long test name selected, or paste one.

## Family

The same line draws Find in File (where it pushed Previous and Next out), Go
to File, Go to Symbol and the New File, New Folder and Rename boxes. The F2
rename box at the cursor had its own copy of the fault.
