# BB-BUG-116 — The Find box text was black on a dark theme

id: BB-BUG-116
family: UIX
status: FIXED
date: 2027-01-02
signature: the query and the file names in Find in Files or Go to File are black on a dark box
source: agent, off-screen picture of the new themes, 2027-01-02
observed: labels, query and rows of the quick-open box are black in every dark theme
cause: the box sets no text colour and hangs on the window root, which set none either, so gpui's default black was used
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps

Pick a dark theme, press Cmd+Shift+F and type.

## Family

The main window only: Settings and the start page set a text colour on their
root. Other popups set their own.
