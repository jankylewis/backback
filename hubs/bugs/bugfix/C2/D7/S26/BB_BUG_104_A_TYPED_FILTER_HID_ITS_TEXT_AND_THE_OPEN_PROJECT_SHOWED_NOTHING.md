# BB-BUG-104 — fix

id: BB-BUG-104
family: UIX
status: FIXED
source: branch `fix/filter-search`

## Change and proof

The filter text keeps its own width; the hint takes only the room left
(`flex_1`, `min_w(0)`, clipped). A search icon `⌕` sits at the row's end:
bright while the filter holds a word, a click searches as Enter does. An
open project with no row for the filter says why: `No test name holds "x".
Press Enter or ⌕ to search the sources`, `Searching the sources…`, or
`No test holds "x"` once searched. Search still starts only on Enter, a paste
or the icon (headmate 2026-12-14: no search while typing).
Test: `a_typed_case_id_stays_visible_and_the_search_icon_finds_it` (window).
Mutations: the old layout gave the text 0 px (red); no no-match row (red);
an icon that does not search (red).

## Lesson

Never give a text field `flex_1` next to a sibling that keeps its full
width: basis 0 lets the sibling take the whole row.
