# BB-TG-026 — The readback pointer missed wrapped rows

id: BB-TG-026
family: TG
status: FIXED
date: 2026-12-16
signature: `hover:<line>:<col>` or `click:` lands on the wrong char with word wrap on
source: `shell/desktop/src/app/script/bb_pointer.rs`
observed: the BB-BUG-106 readback needed a short-line probe file; the pointer used the line's first row
links: fix=yes lesson=yes evidence=no toolgap=none

## Gap and cause

`pointer` placed the mouse at the line's row and shaped the whole line, so a
char on a later wrapped row was aimed at the wrong row and column.

## Fix and proof

`pointer` asks `wrap::spot` for the row that shows the char and shapes only
that row's text, with its indent. Test
`a_click_aimed_at_a_wrapped_char_lands_on_it`; the old aim went red
(caret at column 196, wanted 199).
