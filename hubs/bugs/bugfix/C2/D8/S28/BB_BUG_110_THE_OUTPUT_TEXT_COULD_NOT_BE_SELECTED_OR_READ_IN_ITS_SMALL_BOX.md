# BB-BUG-110 — fix

id: BB-BUG-110
family: UIX
status: FIXED
source: branch `feat/output-dock` (BB-FEAT-128)

## Change and proof

The box left the Tests panel: it is a pane across the whole window, over the
status bar. Its text is one model (`OutputPane`): lines, wrapped rows and a
selection in lines and columns, so a resize or more output keeps the
selection on its text. A drag selects, two clicks take a word, three the
line; Cmd+C copies, Cmd+A selects all; long lines follow Word wrap. A click
opens a file only on a stack frame: before, a click anywhere in the box did,
which a click to select would have set off. Window tests in
`tests_panel/view/window_tests/pane.rs` and `shown.rs`.

The readback found three more, the last in a picture drawn off screen
(BB-TG-028). A fixed 240 points held fewer than 8 lines at the headmate's
font size, so the pane is a third of the window until its edge is dragged. A
run's counts were glued to its first output line (`missing=0Test run for`),
so they have a line of their own. The Settings window had one size for every
font, so at 18 points the Output pane switch was below its edge; it now
opens as tall as its font needs.

Found by its own test before release: a drag that left the window at the
bottom selected nothing, as a gpui element hears no mouse move past its own
edge. The pane now listens on the window while the button is down.

## Lesson

A pane at the window's edge must follow a drag through the window's own
mouse events (`Window::on_mouse_event`), not an element's `on_mouse_move`.
