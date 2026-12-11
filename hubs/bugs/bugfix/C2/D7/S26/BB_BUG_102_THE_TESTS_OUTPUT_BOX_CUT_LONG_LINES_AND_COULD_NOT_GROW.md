# BB-BUG-102 — fix

id: BB-BUG-102
family: UIX
status: FIXED
source: branch `fix/test-output-pane`

## Change and proof

The output box has a drag handle on its top edge (`Edge::TestDetail`, 160
points to start), scrolls both ways (each line keeps its full width), and an
Open in tab link puts the whole text in a read-only editor tab named
`<test> output`: scroll, select, Cmd+F, split; Cmd+S can still save it.
Window tests `the_output_box_drags_taller_and_scrolls_sideways` and
`open_in_tab_shows_the_whole_output_read_only` were red with the old box.
`each_stack_frame_opens_its_own_call_site` now clicks a frame's start: a
full-width line's centre can be past the box's edge.

## Lesson

Text a user must read to debug needs the editor's tools, not a fixed box.
