# Failurereason index — 97 entries (FIXED 84, OBSERVED 10, OPEN 1, ACCEPTED 2)
| Id | Failure reason | Status | fix | lesson | toolgap | Path |
|---|---|---|---|---|---|---|
| BB-BLD-001 | An app built before a fix keeps running from a worktree bundle | FIXED | yes | yes | none | `SHIP/BLD/BB_BLD_001_STALE_APP_RUN_FROM_A_WORKTREE.md` |
| BB-BLD-002 | The `.app` opened no window; a first-frame readback said it did | FIXED | yes | yes | none | `SHIP/BLD/BB_BLD_002_BUNDLE_OPENED_NO_WINDOW.md` |
| BB-CIP-001 | The CI runner has no roslyn-language-server or netcoredbg | FIXED | yes | yes | BB-TG-004 | `SHIP/CIP/S01/BB_CIP_001_CI_RUNNER_HAS_NO_ROSLYN_SERVER.md` |
| BB-LSP-001 | Roslyn tests wait on a fixed wall and count reloads twice | FIXED | yes | yes | none | `APP/LSP/S01/BB_LSP_001_READINESS_WAIT_ON_A_FIXED_WALL.md` |
| BB-PRF-001 | A whole-file syntax tree held 97% of the heap on a 20 MB file | FIXED | yes | yes | none | `SYS/PRF/S01/BB_PRF_001_WHOLE_FILE_SYNTAX_TREE_HOLDS_THE_HEAP.md` |
| BB-PRF-002 | Go to File walked the whole root on the UI thread | FIXED | yes | yes | none | `SYS/PRF/S01/BB_PRF_002_GO_TO_FILE_WALKS_THE_ROOT_ON_THE_UI_THREAD.md` |
| BB-UIX-001 | The cursor is drawn as a text character inside the line | FIXED | yes | yes | BB-TG-003 | `APP/UIX/D1/S01/BB_UIX_001_CURSOR_DRAWN_AS_A_TEXT_CHARACTER.md` |
| BB-LSP-002 | A test took the first event after Open as the diagnostics | FIXED | yes | no | none | `APP/LSP/S01/BB_LSP_002_TEST_TAKES_THE_FIRST_EVENT_AFTER_OPEN.md` |
| BB-CIP-002 | A runner label no hosted machine serves keeps the job queued | FIXED | yes | no | none | `SHIP/CIP/S01/BB_CIP_002_RUNNER_LABEL_NEVER_GETS_A_MACHINE.md` |
| BB-LSP-003 | Problems still counted a deleted error 6 s after the edit | OPEN | no | no | none | `APP/LSP/S01/BB_LSP_003_DIAGNOSTICS_LAG_AFTER_A_DELETE.md` |
| BB-UIX-002 | Minimize acted on `cx.active_window()`, None while another app is active | FIXED | yes | yes | BB-TG-005 | `APP/UIX/D1/S01/BB_UIX_002_MINIMIZE_ON_THE_ACTIVE_WINDOW.md` |
| BB-PRC-001 | A child process group outlives its owner | FIXED | yes | yes | none | `SYS/PRC/S01/BB_PRC_001_A_CHILD_GROUP_OUTLIVES_ITS_OWNER.md` |
| BB-LSP-004 | `open --restore` can exit before Roslyn logs the restore | FIXED | yes | no | none | `APP/LSP/S01/BB_LSP_004_RESTORE_LINE_AFTER_OPEN_EXITS.md` |
| BB-UIX-003 | The gutter kept 50 px when zoomed, so line numbers ran into the code | FIXED | yes | no | none | `APP/UIX/D1/S01/BB_UIX_003_GUTTER_WIDTH_FIXED_WHEN_ZOOMED.md` |
| BB-PRC-002 | `dotnet build` spawned from a background thread never finished | FIXED | yes | yes | none | `SYS/PRC/S01/BB_PRC_002_BUILD_SPAWNED_FROM_A_BACKGROUND_THREAD_HANGS.md` |
| BB-PRC-003 | `SN` Roslyn came from a niced readback launch, not the app | OBSERVED | no | no | BB-TG-006 | `SYS/PRC/S01/BB_PRC_003_TOOLS_SPAWNED_FROM_BACKGROUND_THREADS.md` |
| BB-LSP-005 | A test asserted a Roslyn log line that only a side effect writes | FIXED | yes | yes | none | `APP/LSP/S02/BB_LSP_005_TEST_ASSERTED_AN_INCIDENTAL_ROSLYN_LOG_LINE.md` |
| BB-CIP-003 | A yanked transitive crate fails `cargo deny` on CI | FIXED | yes | yes | none | `SHIP/CIP/S01/BB_CIP_003_A_YANKED_TRANSITIVE_CRATE_FAILS_CARGO_DENY.md` |
| BB-CIP-004 | A check no runner took was merged over | FIXED | yes | yes | none | `SHIP/CIP/S01/BB_CIP_004_A_CHECK_NO_RUNNER_TOOK_WAS_MERGED_OVER.md` |
| BB-CIP-005 | Cleanup ran on an open PR | FIXED | yes | yes | none | `SHIP/CIP/S02/BB_CIP_005_CLEANUP_RAN_ON_AN_OPEN_PR.md` |
| BB-CIP-006 | A new advisory on url fails cargo deny | OBSERVED | yes | no | none | `SHIP/CIP/S02/BB_CIP_006_A_NEW_ADVISORY_ON_URL_FAILS_CARGO_DENY.md` |
| BB-GAT-001 | A property test asked more than tree-sitter promises | FIXED | yes | yes | none | `SHIP/GAT/D1/S01/BB_GAT_001_A_PROPERTY_TEST_ASKED_MORE_THAN_TREE_SITTER_PROMISES.md` |
| BB-GAT-002 | A fixture folder shared by parallel test processes | FIXED | yes | yes | none | `SHIP/GAT/D1/S01/BB_GAT_002_A_FIXTURE_FOLDER_SHARED_BY_PARALLEL_TEST_PROCESSES.md` |
| BB-GAT-003 | A fixed sleep was too short on a loaded runner | FIXED | yes | yes | none | `SHIP/GAT/D1/S01/BB_GAT_003_A_FIXED_SLEEP_WAS_TOO_SHORT_ON_A_LOADED_RUNNER.md` |
| BB-GAT-004 | A menu item added without the full suite | FIXED | yes | yes | none | `SHIP/GAT/D1/S01/BB_GAT_004_A_MENU_ITEM_ADDED_WITHOUT_THE_FULL_SUITE.md` |
| BB-DAP-001 | netcoredbg's `exceptionInfo` names the CLR category and the module, not the type and message | FIXED | yes | yes | none | `APP/DAP/BB_DAP_001_EXCEPTION_INFO_NAMES_THE_CATEGORY_AND_MODULE.md` |
| BB-LSP-006 | A restore that ends during the load is waited for again, 120 s, then `restored : false` | FIXED | yes | yes | none | `APP/LSP/S02/BB_LSP_006_A_RESTORE_THAT_ENDS_DURING_THE_LOAD_IS_WAITED_FOR_AGAIN.md` |
| BB-ENV-001 | An app launched by launchd has no shell PATH, so dotnet and netcoredbg are not found | FIXED | yes | yes | BB-TG-012 | `SYS/ENV/BB_ENV_001_AN_APP_LAUNCHED_BY_LAUNCHD_HAS_NO_SHELL_PATH.md` |
| BB-UIX-004 | A CRLF line break counted as two cursor stops | FIXED | yes | yes | none | `APP/UIX/D1/S01/BB_UIX_004_A_CRLF_LINE_BREAK_COUNTED_AS_TWO_CURSOR_STOPS.md` |
| BB-UIX-005 | The key map ignored Option and Ctrl | FIXED | yes | yes | none | `APP/UIX/D1/S02/BB_UIX_005_THE_KEY_MAP_IGNORED_OPTION_AND_CTRL.md` |
| BB-UIX-006 | Editor rows had no horizontal offset, so the list clipped every wide line | FIXED | yes | yes | none | `APP/UIX/D1/S02/BB_UIX_006_ROWS_HAD_NO_HORIZONTAL_OFFSET.md` |
| BB-UIX-007 | Tab and the Cmd deletes had no line-wise commands: Tab typed over the selection, Cmd+Backspace did nothing | FIXED | yes | yes | none | `APP/UIX/D1/S02/BB_UIX_007_TAB_AND_THE_CMD_DELETES_HAD_NO_LINE_COMMANDS.md` |
| BB-UIX-008 | The Cmd map lacked Select All and the comment toggle | FIXED | yes | yes | none | `APP/UIX/D1/S02/BB_UIX_008_THE_CMD_MAP_LACKED_SELECT_ALL_AND_THE_COMMENT_TOGGLE.md` |
| BB-UIX-009 | The rename box did not select the old name, so a typed name was glued onto it | FIXED | yes | yes | none | `APP/UIX/D1/S03/BB_UIX_009_THE_RENAME_BOX_DID_NOT_SELECT_THE_OLD_NAME.md` |
| BB-LSP-007 | An edit pulled diagnostics again only for its own file, so other open files kept lists of the old text | FIXED | yes | yes | none | `APP/LSP/S02/BB_LSP_007_AN_EDIT_PULLED_AGAIN_ONLY_ITS_OWN_FILE.md` |
| BB-UIX-010 | The key map lacked VS Code's line commands | FIXED | yes | yes | none | `APP/UIX/D1/S03/BB_UIX_010_THE_KEY_MAP_LACKED_VS_CODES_LINE_COMMANDS.md` |
| BB-UIX-011 | Editor rows were only as wide as their text, so a click past the text hit nothing | FIXED | yes | yes | none | `APP/UIX/D1/S03/BB_UIX_011_EDITOR_ROWS_WERE_ONLY_AS_WIDE_AS_THEIR_TEXT.md` |
| BB-UIX-012 | A ▾ written into a label promised a fold the row could not do | FIXED | yes | yes | none | `APP/UIX/D1/S03/BB_UIX_012_A_FOLD_MARKER_WITH_NO_FOLD.md` |
| BB-UIX-013 | The only stop sat in the toolbar, far from the ▶ that started the run | FIXED | yes | yes | none | `APP/UIX/D2/S04/BB_UIX_013_THE_STOP_WAS_FAR_FROM_THE_RUN.md` |
| BB-PRC-004 | Temp folders named by pid were never removed: a static or a quit never drops | FIXED | yes | yes | none | `SYS/PRC/S01/BB_PRC_004_TEMP_FOLDERS_OUTLIVE_THEIR_PROCESS.md` |
| BB-UIX-014 | A folder with only `__pycache__` reads as a tree that hides files | OBSERVED | no | yes | none | `APP/UIX/D2/S04/BB_UIX_014_A_FOLDER_OF_ONLY_CACHES_READS_AS_A_TREE_THAT_HIDES_FILES.md` |
| BB-PRF-003 | Roslyn ran the server GC: 2.4 GB where the workstation GC keeps 0.66 GB | FIXED | yes | yes | none | `SYS/PRF/S01/BB_PRF_003_ROSLYN_RAN_THE_SERVER_GC.md` |
| BB-PRF-004 | Every frame shaped and styled the whole line: seconds a key past 100 000 chars | FIXED | yes | yes | none | `SYS/PRF/S01/BB_PRF_004_EVERY_FRAME_SHAPED_AND_STYLED_THE_WHOLE_LINE.md` |
| BB-PRF-005 | The dotnet tool launcher stayed alive as Roslyn's parent | FIXED | yes | yes | none | `SYS/PRF/S02/BB_PRF_005_THE_DOTNET_TOOL_LAUNCHER_STAYED_ALIVE_AS_ROSLYNS_PARENT.md` |
| BB-PRF-006 | Find in Files read one file at a time | FIXED | yes | yes | none | `SYS/PRF/S02/BB_PRF_006_FIND_IN_FILES_READ_ONE_FILE_AT_A_TIME.md` |
| BB-PRF-007 | The language walk ran on the UI thread before the first frame | FIXED | yes | yes | none | `SYS/PRF/S02/BB_PRF_007_THE_LANGUAGE_WALK_RAN_ON_THE_UI_THREAD_BEFORE_THE_FIRST_FRAME.md` |
| BB-UIX-015 | Save never compared the file with what it had read, so an outside change was lost | FIXED | yes | yes | none | `APP/UIX/D2/S04/BB_UIX_015_SAVE_NEVER_COMPARED_THE_FILE_WITH_WHAT_IT_HAD_READ.md` |
| BB-UIX-016 | The Explorer read each folder once, so outside changes never showed | FIXED | yes | yes | none | `APP/UIX/D2/S04/BB_UIX_016_THE_EXPLORER_READ_EACH_FOLDER_ONCE.md` |
| BB-PRC-005 | Two intel workers in one process shared and removed one owned temp folder | FIXED | yes | yes | BB-TG-017 | `SYS/PRC/S02/BB_PRC_005_TWO_WORKERS_SHARED_ONE_OWNED_TEMP_FOLDER.md` |
| BB-PRC-006 | Dev-tool logs and scratch folders grew; a reused pid kept a dead owner's folder | FIXED | yes | no | none | `SYS/PRC/S02/BB_PRC_006_DEV_TOOL_TEMP_FILES_GREW_AND_A_REUSED_PID_KEPT_A_FOLDER.md` |
| BB-PRC-007 | A Roslyn worker test left a child running | FIXED | yes | no | none | `SYS/PRC/S02/BB_PRC_007_A_ROSLYN_WORKER_TEST_LEFT_A_CHILD_RUNNING.md` |
| BB-BLD-003 | A merged fix was reported before it was installed | FIXED | yes | yes | BB-TG-019 | `SHIP/BLD/BB_BLD_003_A_MERGED_FIX_WAS_REPORTED_BEFORE_IT_WAS_INSTALLED.md` |
| BB-BLD-004 | The Dock draws a tile behind a bundle icon | FIXED | yes | yes | none | `SHIP/BLD/BB_BLD_004_THE_DOCK_DRAWS_A_TILE_BEHIND_A_BUNDLE_ICON.md` |
| BB-GAT-005 | A test waited for a search it had not started | FIXED | yes | yes | none | `SHIP/GAT/D1/S02/BB_GAT_005_A_TEST_WAITED_FOR_A_SEARCH_IT_HAD_NOT_STARTED.md` |
| BB-GAT-006 | A worktree was edited while its gate ran | FIXED | yes | yes | none | `SHIP/GAT/D1/S02/BB_GAT_006_A_WORKTREE_WAS_EDITED_WHILE_ITS_GATE_RAN.md` |
| BB-GAT-007 | Audit fixes went to the gate unbuilt | FIXED | yes | yes | none | `SHIP/GAT/D1/S02/BB_GAT_007_AUDIT_FIXES_WENT_TO_THE_GATE_UNBUILT.md` |
| BB-ENV-002 | A gate on every core overheated the Mac | FIXED | yes | yes | none | `SYS/ENV/BB_ENV_002_A_GATE_ON_EVERY_CORE_OVERHEATED_THE_MAC.md` |
| BB-LSP-008 | A killed server was reported stopped after one second under load | FIXED | yes | yes | none | `APP/LSP/S02/BB_LSP_008_A_KILLED_SERVER_WAS_REPORTED_STOPPED_AFTER_ONE_SECOND_UNDER_LOAD.md` |
| BB-PRC-008 | A debug-test run outlived its test binary (session thread killed at exit) | FIXED | yes | yes | none | `SYS/PRC/S02/BB_PRC_008_A_DEBUG_TEST_RUN_OUTLIVED_ITS_TEST_BINARY.md` |
| BB-PRC-009 | A child group outlives an owner that skips its cleanup (SIGKILL, abort, exit) | FIXED | yes | yes | none | `SYS/PRC/S03/BB_PRC_009_A_CHILD_GROUP_OUTLIVES_AN_OWNER_THAT_SKIPS_CLEANUP.md` |
| BB-PRC-010 | A test fixture's own `dotnet build` left a compiler server (`VBCSCompiler`) | FIXED | yes | yes | none | `SYS/PRC/S03/BB_PRC_010_A_TEST_FIXTURE_BUILD_LEFT_A_COMPILER_SERVER.md` |
| BB-GAT-008 | A test wildcard arm reached the gate unlinted | FIXED | yes | yes | none | `SHIP/GAT/D1/S02/BB_GAT_008_A_TEST_WILDCARD_ARM_REACHED_THE_GATE_UNLINTED.md` |
| BB-GAT-009 | A patched local adapter hid a CI-only branch | FIXED | yes | yes | none | `SHIP/GAT/D1/S03/BB_GAT_009_A_PATCHED_LOCAL_ADAPTER_HID_A_CI_ONLY_BRANCH.md` |
| BB-GAT-010 | A window test waited with no deadline that could fire | FIXED | yes | yes | none | `SHIP/GAT/D1/S03/BB_GAT_010_A_WINDOW_TEST_WAITED_WITH_NO_DEADLINE_THAT_COULD_FIRE.md` |
| BB-GAT-011 | The lexer dropped an escaped line break | FIXED | yes | yes | none | `SHIP/GAT/D1/S03/BB_GAT_011_THE_LEXER_DROPPED_AN_ESCAPED_LINE_BREAK.md` |
| BB-GAT-012 | One local build job hid a duplicate CI error | OBSERVED | yes | yes | none | `SHIP/GAT/D1/S03/BB_GAT_012_ONE_LOCAL_BUILD_JOB_HID_A_DUPLICATE_CI_ERROR.md` |
| BB-LSP-009 | A content modified reply was shown as a failure | FIXED | yes | yes | none | `APP/LSP/S03/BB_LSP_009_A_CONTENT_MODIFIED_REPLY_WAS_SHOWN_AS_A_FAILURE.md` |
| BB-LSP-010 | A failed answer was named after Roslyn | FIXED | yes | yes | none | `APP/LSP/S03/BB_LSP_010_A_FAILED_ANSWER_WAS_NAMED_AFTER_ROSLYN.md` |
| BB-LSP-011 | An empty rename plan opened a preview | FIXED | yes | yes | none | `APP/LSP/S03/BB_LSP_011_AN_EMPTY_RENAME_PLAN_OPENED_A_PREVIEW.md` |
| BB-LSP-012 | A Cargo.lock appeared in the workspace on open (accepted by ruling 2026-11-19) | ACCEPTED | no | no | none | `APP/LSP/S03/BB_LSP_012_A_CARGO_LOCK_APPEARED_IN_THE_WORKSPACE_ON_OPEN.md` |
| BB-LSP-013 | A restart sent every tab to every server | FIXED | yes | yes | none | `APP/LSP/S04/BB_LSP_013_A_RESTART_SENT_EVERY_TAB_TO_EVERY_SERVER.md` |
| BB-ENV-003 | The fallback PATH missed rustup's folder | FIXED | yes | yes | none | `SYS/ENV/BB_ENV_003_THE_FALLBACK_PATH_MISSED_RUSTUPS_FOLDER.md` |
| BB-GAT-013 | A variant test's real-tool branch had never run | FIXED | yes | yes | none | `SHIP/GAT/D1/S04/BB_GAT_013_A_VARIANT_TESTS_REAL_TOOL_BRANCH_HAD_NEVER_RUN.md` |
| BB-GAT-014 | A real server thread woke gpui's test scheduler | FIXED | yes | yes | none | `SHIP/GAT/D1/S04/BB_GAT_014_A_REAL_SERVER_THREAD_WOKE_GPUIS_TEST_SCHEDULER.md` |
| BB-GAT-015 | A short request deadline also bounded the server start | FIXED | yes | yes | none | `SHIP/GAT/D1/S04/BB_GAT_015_A_SHORT_REQUEST_DEADLINE_ALSO_BOUNDED_THE_SERVER_START.md` |
| BB-GAT-016 | CI ran only the missing-tool branch | OBSERVED | yes | yes | none | `SHIP/GAT/D1/S04/BB_GAT_016_CI_RAN_ONLY_THE_MISSING_TOOL_BRANCH.md` |
| BB-UIX-017 | Back needed an open tab and its arrow trusted a non-empty stack | FIXED | yes | yes | none | `APP/UIX/D2/S05/BB_UIX_017_BACK_NEEDED_AN_OPEN_TAB_AND_ITS_ARROW_TRUSTED_A_NON_EMPTY_STACK.md` |
| BB-UIX-018 | A failed open kept the jump that waited for it and named no file | FIXED | yes | yes | none | `APP/UIX/D2/S05/BB_UIX_018_A_FAILED_OPEN_KEPT_THE_JUMP_THAT_WAITED_FOR_IT.md` |
| BB-UIX-019 | The breakpoint store outlived its file | FIXED | yes | yes | none | `APP/UIX/D2/S05/BB_UIX_019_THE_BREAKPOINT_STORE_OUTLIVED_ITS_FILE.md` |
| BB-UIX-020 | A path that did not resolve was always called remote | FIXED | yes | yes | none | `APP/UIX/D2/S05/BB_UIX_020_A_PATH_THAT_DID_NOT_RESOLVE_WAS_ALWAYS_CALLED_REMOTE.md` |
| BB-UIX-021 | A file argument looked only for a C# solution | FIXED | yes | yes | none | `APP/UIX/D2/S06/BB_UIX_021_A_FILE_ARGUMENT_LOOKED_ONLY_FOR_A_CSHARP_SOLUTION.md` |
| BB-UIX-022 | C#-only chrome was not tied to the window's languages | FIXED | yes | yes | none | `APP/UIX/D2/S06/BB_UIX_022_CSHARP_ONLY_CHROME_WAS_NOT_TIED_TO_THE_WINDOWS_LANGUAGES.md` |
| BB-UIX-023 | The start page list had no scroll handle and its heading sat in the header | FIXED | yes | yes | none | `APP/UIX/D2/S06/BB_UIX_023_THE_START_PAGE_LIST_HAD_NO_SCROLL_HANDLE_AND_ITS_HEADING_SAT_IN_THE_HEADER.md` |
| BB-UIX-024 | A tool's whole stderr was shown in a narrow section | FIXED | yes | yes | none | `APP/UIX/D2/S06/BB_UIX_024_A_TOOLS_WHOLE_STDERR_WAS_SHOWN_IN_A_NARROW_SECTION.md` |
| BB-UIX-025 | A language-neutral path fell back to C# | FIXED | yes | yes | none | `APP/UIX/D2/S07/BB_UIX_025_A_LANGUAGE_NEUTRAL_PATH_FELL_BACK_TO_CSHARP.md` |
| BB-UIX-026 | An auto-detected language set acted as the user's choice | FIXED | yes | no | none | `APP/UIX/D2/S07/BB_UIX_026_AN_AUTO_DETECTED_LANGUAGE_SET_ACTED_AS_THE_USERS_CHOICE.md` |
| BB-GAT-017 | A test-only module in a source file reached the gate unlinted | FIXED | yes | yes | none | `SHIP/GAT/D2/S05/BB_GAT_017_A_TEST_ONLY_MODULE_IN_A_SOURCE_FILE_REACHED_THE_GATE_UNLINTED.md` |
| BB-GAT-018 | A timed walk hold and a kept server link failed under CI load | FIXED | yes | yes | none | `SHIP/GAT/D2/S05/BB_GAT_018_A_TIMED_WALK_HOLD_AND_A_KEPT_SERVER_LINK_FAILED_UNDER_CI_LOAD.md` |
| BB-GAT-019 | A test probe matched its own command line | FIXED | yes | no | none | `SHIP/GAT/D2/S05/BB_GAT_019_A_TEST_PROBE_MATCHED_ITS_OWN_COMMAND_LINE.md` |
| BB-GAT-020 | A kill test acted on a timer before its processes existed | FIXED | yes | no | none | `SHIP/GAT/D2/S05/BB_GAT_020_A_KILL_TEST_ACTED_ON_A_TIMER_BEFORE_ITS_PROCESSES_EXISTED.md` |
| BB-GAT-021 | A quit test waited for a missing Roslyn process | OBSERVED | yes | yes | none | `SHIP/GAT/D2/S06/BB_GAT_021_A_QUIT_TEST_WAITED_FOR_A_MISSING_ROSLYN_PROCESS.md` |
| BB-GAT-022 | A full gate stalled in a .NET list test | OBSERVED | yes | yes | none | `SHIP/GAT/D2/S06/BB_GAT_022_A_FULL_GATE_STALLED_IN_A_DOTNET_LIST_TEST.md` |
| BB-GAT-023 | A source guard read a directory as a file | OBSERVED | yes | yes | none | `SHIP/GAT/D2/S06/BB_GAT_023_A_SOURCE_GUARD_READ_A_DIRECTORY_AS_A_FILE.md` |
| BB-GAT-024 | Fixture read denied during a gate rerun | OBSERVED | yes | yes | none | `SHIP/GAT/D2/S06/BB_GAT_024_FIXTURE_READ_DENIED_DURING_A_GATE_RERUN.md` |
| BB-PRF-008 | The Rust and Python grammars grew the binary by a tenth | ACCEPTED | no | yes | none | `SYS/PRF/S02/BB_PRF_008_THE_RUST_AND_PYTHON_GRAMMARS_GREW_THE_BINARY_BY_A_TENTH.md` |
| BB-PRF-009 | A first open of a many-folder tree still waits for the walk | FIXED | yes | yes | none | `SYS/PRF/S03/BB_PRF_009_A_FIRST_OPEN_OF_A_MANY_FOLDER_TREE_STILL_WAITS_FOR_THE_WALK.md` |
| BB-UIX-027 | A filter query outgrew its panel | OBSERVED | yes | yes | none | `APP/UIX/D2/S07/BB_UIX_027_A_FILTER_QUERY_OUTGREW_ITS_PANEL.md` |
