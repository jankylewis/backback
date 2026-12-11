# BB-BUG-100 — A right-click in an Apex spec opened no menu

id: BB-BUG-100
family: UIX
status: FIXED
date: 2026-12-11
signature: right-click inside an `[ApexTest]` method in the editor: no Run / Debug menu, nothing happens; no gutter ▶ on it either
source: headmate report 2026-12-11 (screenshot: `DetailTableDetailsSpec.cs`, NMC desktop spec, right-click right of the text)
source: `bb_crates/bb_core/syntax/src/test_marks.rs` (`has_test_attribute`)
observed: the spec's test attribute is `[ApexTest(...)]` (`dna-nemocatalog-tx/NmcTx/NmcAuto/_NmcDesktop/Tests/Detail/TableDetails/DetailTableDetailsSpec.cs:16`), read-only look
cause: the editor took a method as a test only with `[Test]` or `[TestCase]`; `holding` in `editor/view/chrome/test_marks.rs` found no test, so the right-click returned before any menu
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

Open an Apex spec file (every NMC desktop spec), right-click inside a test
method: nothing opens. The same file had no gutter ▶. Not checked: the
installed app on the real NMC solution after the fix.
