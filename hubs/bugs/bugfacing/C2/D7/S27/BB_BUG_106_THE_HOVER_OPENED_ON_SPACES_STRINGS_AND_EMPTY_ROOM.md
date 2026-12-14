# BB-BUG-106 — The hover opened on spaces, strings and empty room

id: BB-BUG-106
family: UIX
status: FIXED
date: 2026-12-14
signature: a `class System.String` hover pops up with the mouse on empty room, a space or a string literal
source: headmate report 2026-12-14 ("too noisy"; the hover only when on a word)
observed: hover asked at the nearest caret column, so any x mapped to some char, strings included
cause: `mouse_move` passed `char_at` (nearest boundary) to `hover_move` with no word or string check
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

Rest the mouse past a line's end, on a space, or in a string: a hover opens.
Readback 2026-12-14 (release build, real Roslyn on a scratch MbTx copy, short
lines): on `Count` -> `int Probe.Count()`; past the line's end -> closed; indent,
string, `(` -> none; on `Probe` -> `class Probe`.
