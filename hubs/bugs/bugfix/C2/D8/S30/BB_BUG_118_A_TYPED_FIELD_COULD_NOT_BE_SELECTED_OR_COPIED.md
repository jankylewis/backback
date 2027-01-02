# BB-BUG-118 — fix

id: BB-BUG-118
family: UIX
status: FIXED
source: branch `fix/find-files-textbox`

## Change and proof

`TextLine` (`bb_quick_open/bb_model/bb_line`) is the one text box of every
typed field: a press puts the caret, a drag and Shift select, two clicks take
a word and three all of it; Cmd+A, C, X, V, Z and Shift+Cmd+Z; a long text
scrolls with its caret in sight. Marked text is drawn in the theme's `text`
and `bg` swapped: `selection` is a popup's own ground in Nord (seen in an
off-screen picture, pinned for every theme in `bb_theme::tests`). Tests: `bb_line::tests` (the keys; the mouse
in each find field and both filters; a press in a scrolled text), and the
fields' own tests from before.

## Lesson

A second field with its own key code is a copy that stays behind: a typed
field is a `TextLine`, never a `String` with a caret drawn after it.
