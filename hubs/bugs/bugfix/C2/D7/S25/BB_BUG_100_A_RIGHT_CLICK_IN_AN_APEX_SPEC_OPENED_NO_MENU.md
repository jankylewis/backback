# BB-BUG-100 — fix

id: BB-BUG-100
family: UIX
status: FIXED
source: branch `fix/apextest-attr`

## Change and proof

One rule, `bb_syntax::is_test_attribute`, names every test attribute the
runners know: NUnit `Test`, `TestCase`, `TestCaseSource`, `Theory`; xUnit
`Fact`, `Theory`; `MSTest` `TestMethod`, `DataTestMethod`; Apex `ApexTest`;
with or without a namespace and the `Attribute` suffix. The editor's gutter
▶ and its right-click menu both read it. Tests:
`an_apex_test_is_a_test_with_its_case_id_in_its_head`,
`every_runner_test_attribute_counts_and_no_other` (both red with `ApexTest`
taken out of the list), and the window test
`a_right_click_inside_an_apex_test_opens_its_menu`.

## Lesson

A test framework's own attribute is still a test. Check what the real
solutions write before a list of names is called complete.
