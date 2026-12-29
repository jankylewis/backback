# failures/failurereason/SHIP

Index of this folder; the hub-level `bb_INDEX.md` has the full table.

| Entry | What |
|---|---|
| `BLD/` | folder |
| `CIP/` | folder |
| `GAT/` | folder |
| `TRIAGE.md` | triage rows of this layer (BLD, CIP, GAT): signature and first check |

## Entries

| Id | Failure reason | Status | fix | lesson | toolgap | Path |
|---|---|---|---|---|---|---|
| BB-BLD-001 | An app built before a fix keeps running from a worktree bundle | FIXED | yes | yes | none | `BLD/BB_BLD_001_STALE_APP_RUN_FROM_A_WORKTREE.md` |
| BB-BLD-002 | The `.app` opened no window; a first-frame readback said it did | FIXED | yes | yes | none | `BLD/BB_BLD_002_BUNDLE_OPENED_NO_WINDOW.md` |
| BB-CIP-001 | The CI runner has no roslyn-language-server or netcoredbg | FIXED | yes | yes | BB-TG-004 | `CIP/S01/BB_CIP_001_CI_RUNNER_HAS_NO_ROSLYN_SERVER.md` |
| BB-CIP-002 | A runner label no hosted machine serves keeps the job queued | FIXED | yes | no | none | `CIP/S01/BB_CIP_002_RUNNER_LABEL_NEVER_GETS_A_MACHINE.md` |
| BB-CIP-003 | A yanked transitive crate fails `cargo deny` on CI | FIXED | yes | yes | none | `CIP/S01/BB_CIP_003_A_YANKED_TRANSITIVE_CRATE_FAILS_CARGO_DENY.md` |
| BB-CIP-004 | A check no runner took was merged over | FIXED | yes | yes | none | `CIP/S01/BB_CIP_004_A_CHECK_NO_RUNNER_TOOK_WAS_MERGED_OVER.md` |
| BB-CIP-005 | Cleanup ran on an open PR | FIXED | yes | yes | none | `CIP/S02/BB_CIP_005_CLEANUP_RAN_ON_AN_OPEN_PR.md` |
| BB-CIP-006 | A new advisory on url fails cargo deny | OBSERVED | yes | no | none | `CIP/S02/BB_CIP_006_A_NEW_ADVISORY_ON_URL_FAILS_CARGO_DENY.md` |
| BB-CIP-007 | New serde_json advisories and a yanked serde fail cargo deny | OBSERVED | yes | no | none | `CIP/S02/BB_CIP_007_NEW_SERDE_JSON_ADVISORIES_AND_YANKED_SERDE_FAIL_CARGO_DENY.md` |
| BB-CIP-008 | A new advisory on zbus fails cargo deny | OBSERVED | yes | no | none | `CIP/S02/BB_CIP_008_A_NEW_ADVISORY_ON_ZBUS_FAILS_CARGO_DENY.md` |
| BB-GAT-001 | A property test asked more than tree-sitter promises | FIXED | yes | yes | none | `GAT/D1/S01/BB_GAT_001_A_PROPERTY_TEST_ASKED_MORE_THAN_TREE_SITTER_PROMISES.md` |
| BB-GAT-002 | A fixture folder shared by parallel test processes | FIXED | yes | yes | none | `GAT/D1/S01/BB_GAT_002_A_FIXTURE_FOLDER_SHARED_BY_PARALLEL_TEST_PROCESSES.md` |
| BB-GAT-003 | A fixed sleep was too short on a loaded runner | FIXED | yes | yes | none | `GAT/D1/S01/BB_GAT_003_A_FIXED_SLEEP_WAS_TOO_SHORT_ON_A_LOADED_RUNNER.md` |
| BB-GAT-004 | A menu item added without the full suite | FIXED | yes | yes | none | `GAT/D1/S01/BB_GAT_004_A_MENU_ITEM_ADDED_WITHOUT_THE_FULL_SUITE.md` |
| BB-BLD-003 | A merged fix was reported before it was installed | FIXED | yes | yes | BB-TG-019 | `BLD/BB_BLD_003_A_MERGED_FIX_WAS_REPORTED_BEFORE_IT_WAS_INSTALLED.md` |
| BB-BLD-004 | The Dock draws a tile behind a bundle icon | FIXED | yes | yes | none | `BLD/BB_BLD_004_THE_DOCK_DRAWS_A_TILE_BEHIND_A_BUNDLE_ICON.md` |
| BB-GAT-005 | A test waited for a search it had not started | FIXED | yes | yes | none | `GAT/D1/S02/BB_GAT_005_A_TEST_WAITED_FOR_A_SEARCH_IT_HAD_NOT_STARTED.md` |
| BB-GAT-006 | A worktree was edited while its gate ran | FIXED | yes | yes | none | `GAT/D1/S02/BB_GAT_006_A_WORKTREE_WAS_EDITED_WHILE_ITS_GATE_RAN.md` |
| BB-GAT-007 | Audit fixes went to the gate unbuilt | FIXED | yes | yes | none | `GAT/D1/S02/BB_GAT_007_AUDIT_FIXES_WENT_TO_THE_GATE_UNBUILT.md` |
| BB-GAT-008 | A test wildcard arm reached the gate unlinted | FIXED | yes | yes | none | `GAT/D1/S02/BB_GAT_008_A_TEST_WILDCARD_ARM_REACHED_THE_GATE_UNLINTED.md` |
| BB-GAT-009 | A patched local adapter hid a CI-only branch | FIXED | yes | yes | none | `GAT/D1/S03/BB_GAT_009_A_PATCHED_LOCAL_ADAPTER_HID_A_CI_ONLY_BRANCH.md` |
| BB-GAT-010 | A window test waited with no deadline that could fire | FIXED | yes | yes | none | `GAT/D1/S03/BB_GAT_010_A_WINDOW_TEST_WAITED_WITH_NO_DEADLINE_THAT_COULD_FIRE.md` |
| BB-GAT-011 | The lexer dropped an escaped line break | FIXED | yes | yes | none | `GAT/D1/S03/BB_GAT_011_THE_LEXER_DROPPED_AN_ESCAPED_LINE_BREAK.md` |
| BB-GAT-012 | One local build job hid a duplicate CI error | OBSERVED | yes | yes | none | `GAT/D1/S03/BB_GAT_012_ONE_LOCAL_BUILD_JOB_HID_A_DUPLICATE_CI_ERROR.md` |
| BB-GAT-013 | A variant test's real-tool branch had never run | FIXED | yes | yes | none | `GAT/D1/S04/BB_GAT_013_A_VARIANT_TESTS_REAL_TOOL_BRANCH_HAD_NEVER_RUN.md` |
| BB-GAT-014 | A real server thread woke gpui's test scheduler | FIXED | yes | yes | none | `GAT/D1/S04/BB_GAT_014_A_REAL_SERVER_THREAD_WOKE_GPUIS_TEST_SCHEDULER.md` |
| BB-GAT-015 | A short request deadline also bounded the server start | FIXED | yes | yes | none | `GAT/D1/S04/BB_GAT_015_A_SHORT_REQUEST_DEADLINE_ALSO_BOUNDED_THE_SERVER_START.md` |
| BB-GAT-016 | CI ran only the missing-tool branch | OBSERVED | yes | yes | none | `GAT/D1/S04/BB_GAT_016_CI_RAN_ONLY_THE_MISSING_TOOL_BRANCH.md` |
| BB-GAT-017 | A test-only module in a source file reached the gate unlinted | FIXED | yes | yes | none | `GAT/D2/S05/BB_GAT_017_A_TEST_ONLY_MODULE_IN_A_SOURCE_FILE_REACHED_THE_GATE_UNLINTED.md` |
| BB-GAT-018 | A timed walk hold and a kept server link failed under CI load | FIXED | yes | yes | none | `GAT/D2/S05/BB_GAT_018_A_TIMED_WALK_HOLD_AND_A_KEPT_SERVER_LINK_FAILED_UNDER_CI_LOAD.md` |
| BB-GAT-019 | A test probe matched its own command line | FIXED | yes | no | none | `GAT/D2/S05/BB_GAT_019_A_TEST_PROBE_MATCHED_ITS_OWN_COMMAND_LINE.md` |
| BB-GAT-020 | A kill test acted on a timer before its processes existed | FIXED | yes | no | none | `GAT/D2/S05/BB_GAT_020_A_KILL_TEST_ACTED_ON_A_TIMER_BEFORE_ITS_PROCESSES_EXISTED.md` |
| BB-GAT-021 | A quit test waited for a missing Roslyn process | OBSERVED | yes | yes | none | `GAT/D2/S06/BB_GAT_021_A_QUIT_TEST_WAITED_FOR_A_MISSING_ROSLYN_PROCESS.md` |
| BB-GAT-022 | A full gate stalled in a .NET list test | OBSERVED | yes | yes | none | `GAT/D2/S06/BB_GAT_022_A_FULL_GATE_STALLED_IN_A_DOTNET_LIST_TEST.md` |
| BB-GAT-023 | A source guard read a directory as a file | OBSERVED | yes | yes | none | `GAT/D2/S06/BB_GAT_023_A_SOURCE_GUARD_READ_A_DIRECTORY_AS_A_FILE.md` |
| BB-GAT-024 | Fixture read denied during a gate rerun | OBSERVED | yes | yes | none | `GAT/D2/S06/BB_GAT_024_FIXTURE_READ_DENIED_DURING_A_GATE_RERUN.md` |
