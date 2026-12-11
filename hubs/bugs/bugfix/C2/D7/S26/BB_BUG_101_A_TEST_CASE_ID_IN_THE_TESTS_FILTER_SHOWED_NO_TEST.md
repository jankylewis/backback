# BB-BUG-101 — fix

id: BB-BUG-101
family: UIX
status: FIXED
source: branch `fix/apextest-attr`

## Change and proof

Enter or a paste in the filter now reads every project's own `.cs` files
that hold its word, and names the tests whose head (first attribute through
the method name) holds the filter. The rows show a test when its full name
or its head holds the filter. A typed filter that was not searched names
nothing by head. A hit in a method body does not name its test.
Tests: `the_read_names_the_tests_whose_head_holds_the_filter` (unit) and
`a_pasted_case_id_shows_the_test_that_carries_it` (window).

## Lesson

A filter matches what the user knows about a test: its id and display name
as well as its code name.
