# BB-BUG-106 — fix

id: BB-BUG-106
family: UIX
status: FIXED
source: branch `fix/stale-list`

## Change and proof

The hover asks only for the char drawn under the mouse (`Columns::char_under`,
none past a line's end) when it is a word char outside strings and comments
(`on_word`, the rule links already kept). Cmd+click links are unchanged.
Test: `the_hover_asks_only_on_a_word_of_code` (window). Mutations red: the
old nearest-column hover; no string/comment check.

## Lesson

A pointer feature asks about what is under the pointer, not the nearest
caret place; links and hover share one "word of code" rule.
