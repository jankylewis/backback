# BB-BUG-101 — A test case id in the Tests filter showed no test

id: BB-BUG-101
family: UIX
status: FIXED
date: 2026-12-11
signature: Tests panel `Filter: 60574` (an ADO test case id): `_NmcDesktop` opens with its counts but shows no test row
source: headmate report 2026-12-11 (screenshot: Tests panel, `Filter: 60574`, `_NmcDesktop (0 / 1 / 0 / 368)`)
source: `bb_crates/shell/desktop/src/bb_explorer/panels/tests_panel/actions/scan/bb_search/mod.rs` (`holds`)
observed: the id is only in the spec's attributes, `[AdoCase(60574)]` and `DisplayName = "[TC 60574] ..."` (`DetailTableDetailsSpec.cs:17,21`), never in its full name
cause: the source search found the word and opened the project, but the rows kept only tests whose full name holds the filter
links: fix=yes lesson=yes evidence=no toolgap=none

## Steps and limit

Paste an ADO case id in the Tests filter: the project opens, no row shows.
Not checked: the installed app on the real NMC solution after the fix.
