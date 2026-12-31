# BB-BUG-111 — The last line of the terminal was cut off at a large font

id: BB-BUG-111
family: UIX
status: FIXED
date: 2026-12-31
signature: the last row of the TERMINAL panel is half hidden at 18 points and more
source: found while the panes were made movable (BB-FEAT-129), 2026-12-31
observed: at a large font the last row of the terminal, where the prompt is, is partly below the panel
cause: the row count took 22 points for the title row; at 22 points of text that row is 36 high, so one row too many was counted
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps

Zoom in with Cmd+= to 22 points, open the terminal and fill it: the prompt is
half hidden. Not seen at the default size, where the title is 22 high.
