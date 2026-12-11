# BB-BUG-103 — fix

id: BB-BUG-103
family: SYS
status: FIXED
source: branch `fix/lang-timeout`

## Change and proof

`Detection::present(ticked)` (`bb_core/lang/src/detect.rs`): a whole walk
gives what it saw; a walk cut short also counts every ticked language as
present, because a cut walk proves nothing absent. `finish` uses it, so a
slow first walk no longer turns C# off. A whole walk on a folder without C#
still says `No C# project here`.
Tests `a_walk_cut_short_keeps_every_ticked_language_present` (red with the
old rule) and `a_whole_walk_still_says_a_ticked_language_is_missing`
(`bb_core/lang/tests/cut_short.rs`).

## Lesson

A search cut short by a deadline answers "not found yet", never "absent".

Superseded the same day by BB-FEAT-119 (C# only): the language walk is
gone, so no walk can turn C# off.
