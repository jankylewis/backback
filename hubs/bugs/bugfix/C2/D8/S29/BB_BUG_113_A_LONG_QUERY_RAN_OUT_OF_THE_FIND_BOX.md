# BB-BUG-113 — fix

id: BB-BUG-113
family: UIX
status: FIXED
source: branch `fix/find-box-overflow`

## Change and proof

`intel::view::before_caret` and `after_caret` draw the text on each side of a
caret: both may shrink, the first is cut at its left and the second at its
right, so the text beside the caret is always in sight. The query line and
the F2 box use them. Window tests, both red first:
`a_long_query_stays_in_its_box_with_the_caret_in_sight` (three boxes, four
caret places) and `a_long_new_name_stays_in_the_rename_box`.

## Lesson

A text box needs a test with one word wider than the box: short words hide
the fault.
