# BB-BUG-111 — fix

id: BB-BUG-111
family: UIX
status: FIXED
source: branch `feat/pane-split`

## Change and proof

`strips::body_height` takes the title row as high as its line of text (at
least 22), and the terminal counts its rows from that. The window test
`the_last_line_of_the_terminal_is_in_sight_at_every_size` walks 4 font sizes
and 8 heights; with the fixed 22 put back it is red.

## Lesson

A row of text is as high as its font: never a fixed number beside a font the
user can change.
