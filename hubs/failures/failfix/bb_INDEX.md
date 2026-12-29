# Failfix index

| Id | Status | Fix | Path |
|---|---|---|---|
| BB-BLD-002 | FIXED | GUI binary is the bundle executable; served app verified | `SHIP/BLD/BB_BLD_002_BUNDLE_OPENED_NO_WINDOW.md` |
| BB-LSP-001 | FIXED | Count projects by distinct path; wait on readiness | `APP/LSP/S01/BB_LSP_001_READINESS_WAIT_ON_A_FIXED_WALL.md` |
| BB-PRF-001 | FIXED | Files over 4 MiB parse ±1,000 lines around the view | `SYS/PRF/S01/BB_PRF_001_WHOLE_FILE_SYNTAX_TREE_HOLDS_THE_HEAP.md` |
| BB-UIX-001 | FIXED | One shaped line per row: caret quad, clicks, popups and hover share `Columns` | `APP/UIX/D1/S01/BB_UIX_001_CURSOR_DRAWN_AS_A_TEXT_CHARACTER.md` |
| BB-LSP-002 | FIXED | `first_diagnostics` skips late Progress, names any other event | `APP/LSP/S01/BB_LSP_002_TEST_TAKES_THE_FIRST_EVENT_AFTER_OPEN.md` |
| BB-CIP-001 | FIXED | CI installs pinned dotnet, Roslyn server and netcoredbg; `--no-fail-fast` | `SHIP/CIP/S01/BB_CIP_001_CI_RUNNER_HAS_NO_ROSLYN_SERVER.md` |
| BB-CIP-002 | FIXED | `runs-on: macos-latest` | `SHIP/CIP/S01/BB_CIP_002_RUNNER_LABEL_NEVER_GETS_A_MACHINE.md` |
| BB-UIX-002 | FIXED | Minimize/Zoom handled on the root view with its own Window | `APP/UIX/D1/S01/BB_UIX_002_MINIMIZE_ON_THE_ACTIVE_WINDOW.md` |
| BB-PRC-001 | FIXED | Own every child's process group; every exit ends the registry | `SYS/PRC/S01/BB_PRC_001_A_CHILD_GROUP_OUTLIVES_ITS_OWNER.md` |
| BB-UIX-003 | FIXED | Gutter width scales with the size | `APP/UIX/D1/S01/BB_UIX_003_GUTTER_WIDTH_FIXED_WHEN_ZOOMED.md` |
| BB-PRC-002 | FIXED | Spawn on the UI thread, wait in the background | `SYS/PRC/S01/BB_PRC_002_BUILD_SPAWNED_FROM_A_BACKGROUND_THREAD_HANGS.md` |
| BB-BLD-001 | FIXED | `install.sh` from clean `master` to `/Applications`; `BBCommit` stamp | `SHIP/BLD/BB_BLD_001_INSTALL_FROM_MASTER.md` |
| BB-LSP-004 | FIXED | `bb open --restore` waits for a restore end line before shutdown | `APP/LSP/S01/BB_LSP_004_RESTORE_LINE_AFTER_OPEN_EXITS.md` |
| BB-PRF-002 | FIXED | Box opens at once; files list on the background executor | `SYS/PRF/S01/BB_PRF_002_GO_TO_FILE_WALKS_THE_ROOT_ON_THE_UI_THREAD.md` |
| BB-LSP-005 | FIXED | Assert the server reply to our own request (shutdown), not a side-effect line | `APP/LSP/S02/BB_LSP_005_TEST_ASSERTED_AN_INCIDENTAL_ROSLYN_LOG_LINE.md` |
| BB-CIP-003 | FIXED | `cargo update -p async-executor` 1.14.0 -> 1.14.1 | `SHIP/CIP/S01/BB_CIP_003_A_YANKED_TRANSITIVE_CRATE_FAILS_CARGO_DENY.md` |
| BB-CIP-004 | FIXED | merge only when every `--json bucket` is `pass`; rerun a no-runner check | `SHIP/CIP/S01/BB_CIP_004_A_CHECK_NO_RUNNER_TOOK_WAS_MERGED_OVER.md` |
| BB-CIP-005 | FIXED | Clean up only when the state's value is MERGED; `-d`, no `--force` | `SHIP/CIP/S02/BB_CIP_005_CLEANUP_RAN_ON_AN_OPEN_PR.md` |
| BB-CIP-006 | OBSERVED | `cargo update -p url --precise 2.5.9` (form_urlencoded 1.2.3 with it) | `SHIP/CIP/S02/BB_CIP_006_A_NEW_ADVISORY_ON_URL_FAILS_CARGO_DENY.md` |
| BB-CIP-007 | OBSERVED | `cargo update -p serde_json` (1.0.157), serde 1.0.230, pin-project-lite 0.2.19 | `SHIP/CIP/S02/BB_CIP_007_NEW_SERDE_JSON_ADVISORIES_AND_YANKED_SERDE_FAIL_CARGO_DENY.md` |
| BB-CIP-008 | OBSERVED | `cargo update -p zbus` (5.19.2), only its four packages | `SHIP/CIP/S02/BB_CIP_008_A_NEW_ADVISORY_ON_ZBUS_FAILS_CARGO_DENY.md` |
| BB-GAT-001 | FIXED | Assert the parse contract: extent always, exact tree on valid text, converge after undo | `SHIP/GAT/D1/S01/BB_GAT_001_A_PROPERTY_TEST_ASKED_MORE_THAN_TREE_SITTER_PROMISES.md` |
| BB-GAT-002 | FIXED | Fixture folder per process (`OwnedTempDir`, `bb-dap-<pid>-<tag>`) | `SHIP/GAT/D1/S01/BB_GAT_002_A_FIXTURE_FOLDER_SHARED_BY_PARALLEL_TEST_PROCESSES.md` |
| BB-GAT-003 | FIXED | `wait:tests` in place of a fixed sleep | `SHIP/GAT/D1/S01/BB_GAT_003_A_FIXED_SLEEP_WAS_TOO_SHORT_ON_A_LOADED_RUNNER.md` |
| BB-GAT-004 | FIXED | The menu test names Word Wrap and counts 8 | `SHIP/GAT/D1/S01/BB_GAT_004_A_MENU_ITEM_ADDED_WITHOUT_THE_FULL_SUITE.md` |
| BB-DAP-001 | FIXED | Headline from `details.fullTypeName` and `details.message`; else the id without its category | `APP/DAP/BB_DAP_001_EXCEPTION_INFO_NAMES_THE_CATEGORY_AND_MODULE.md` |
| BB-LSP-006 | FIXED | `Loaded::restore_ended`; `bb open --restore` waits only when no end line came during the load | `APP/LSP/S02/BB_LSP_006_A_RESTORE_THAT_ENDS_DURING_THE_LOAD_IS_WAITED_FOR_AGAIN.md` |
| BB-ENV-001 | FIXED | Adopt the login shell's PATH when there is no TERM; find installed tools in their own folders | `SYS/ENV/BB_ENV_001_AN_APP_LAUNCHED_BY_LAUNCHD_HAS_NO_SHELL_PATH.md` |
| BB-UIX-004 | FIXED | `\r\n` is one line break in every move and edit | `APP/UIX/D1/S01/BB_UIX_004_A_CRLF_LINE_BREAK_COUNTED_AS_TWO_CURSOR_STOPS.md` |
| BB-UIX-005 | FIXED | The key map reads Option and Ctrl first: word moves and deletes, the Emacs line keys | `APP/UIX/D1/S02/BB_UIX_005_THE_KEY_MAP_IGNORED_OPTION_AND_CTRL.md` |
| BB-UIX-006 | FIXED | A per-tab `scroll_x`: clipped text viewport, caret/clicks offset, wheel scroll, caret kept in sight | `APP/UIX/D1/S02/BB_UIX_006_ROWS_HAD_NO_HORIZONTAL_OFFSET.md` |
| BB-UIX-007 | FIXED | Line-wise commands in the text model; Tab, Shift+Tab, Cmd+Backspace, Cmd+Delete get their own arms | `APP/UIX/D1/S02/BB_UIX_007_TAB_AND_THE_CMD_DELETES_HAD_NO_LINE_COMMANDS.md` |
| BB-UIX-008 | FIXED | `select_all` and `toggle_line_comment` in the text model, arms in `command_key` | `APP/UIX/D1/S02/BB_UIX_008_THE_CMD_MAP_LACKED_SELECT_ALL_AND_THE_COMMENT_TOGGLE.md` |
| BB-UIX-009 | FIXED | `RenameInput::fresh`: the old name opens selected; the first key replaces it | `APP/UIX/D1/S03/BB_UIX_009_THE_RENAME_BOX_DID_NOT_SELECT_THE_OLD_NAME.md` |
| BB-LSP-007 | FIXED | Every change and every refresh marks every open document; refresh support declared | `APP/LSP/S02/BB_LSP_007_AN_EDIT_PULLED_AGAIN_ONLY_ITS_OWN_FILE.md` |
| BB-LSP-008 | FIXED | `kill_child`: a crash-like KILL to the server; the group ends on drop | `APP/LSP/S02/BB_LSP_008_A_KILLED_SERVER_WAS_REPORTED_STOPPED_AFTER_ONE_SECOND_UNDER_LOAD.md` |
| BB-UIX-010 | FIXED | Line commands in the text model, arms in `document_command` and `text_key`; move and copy since BB-BUG-021 | `APP/UIX/D1/S03/BB_UIX_010_THE_KEY_MAP_LACKED_VS_CODES_LINE_COMMANDS.md` |
| BB-UIX-011 | FIXED | `w_full` on the editor row | `APP/UIX/D1/S03/BB_UIX_011_EDITOR_ROWS_WERE_ONLY_AS_WIDE_AS_THEIR_TEXT.md` |
| BB-UIX-012 | FIXED | Heads are rows with a `Group` key, marker from state | `APP/UIX/D1/S03/BB_UIX_012_A_FOLD_MARKER_WITH_NO_FOLD.md` |
| BB-UIX-013 | FIXED | The starting control turns into its stop while running | `APP/UIX/D2/S04/BB_UIX_013_THE_STOP_WAS_FAR_FROM_THE_RUN.md` |
| BB-PRC-004 | FIXED | One owner per folder; sweep what a dead owner left | `SYS/PRC/S01/BB_PRC_004_TEMP_FOLDERS_OUTLIVE_THEIR_PROCESS.md` |
| BB-PRF-003 | FIXED | `DOTNET_gcServer=0` for the Roslyn child unless the user set it | `SYS/PRF/S01/BB_PRF_003_ROSLYN_RAN_THE_SERVER_GC.md` |
| BB-PRF-004 | FIXED | `RENDER_CAP` where a line is shaped and styled | `SYS/PRF/S01/BB_PRF_004_EVERY_FRAME_SHAPED_AND_STYLED_THE_WHOLE_LINE.md` |
| BB-PRF-005 | FIXED | Start the server behind the launcher when exactly one is installed | `SYS/PRF/S02/BB_PRF_005_THE_DOTNET_TOOL_LAUNCHER_STAYED_ALIVE_AS_ROSLYNS_PARENT.md` |
| BB-PRF-006 | FIXED | Batches on up to 8 threads, hits added in file order; walk as listed, then parallel | `SYS/PRF/S02/BB_PRF_006_FIND_IN_FILES_READ_ONE_FILE_AT_A_TIME.md` |
| BB-PRF-007 | FIXED | Walk the launch's folder on its own thread from the start; the window joins it | `SYS/PRF/S02/BB_PRF_007_THE_LANGUAGE_WALK_RAN_ON_THE_UI_THREAD_BEFORE_THE_FIRST_FRAME.md` |
| BB-UIX-015 | FIXED | Stamp at read and write; refuse once on a mismatch | `APP/UIX/D2/S04/BB_UIX_015_SAVE_NEVER_COMPARED_THE_FILE_WITH_WHAT_IT_HAD_READ.md` |
| BB-UIX-016 | FIXED | Re-read loaded folders on the disk check, merged by path | `APP/UIX/D2/S04/BB_UIX_016_THE_EXPLORER_READ_EACH_FOLDER_ONCE.md` |
| BB-PRC-005 | FIXED | A folder per worker (`create_with` + counter) | `SYS/PRC/S02/BB_PRC_005_TWO_WORKERS_SHARED_ONE_OWNED_TEMP_FOLDER.md` |
| BB-PRC-006 | FIXED | Owned scratch folder, newest 50 logs, owner must predate its folder | `SYS/PRC/S02/BB_PRC_006_DEV_TOOL_TEMP_FILES_GREW_AND_A_REUSED_PID_KEPT_A_FOLDER.md` |
| BB-BLD-003 | FIXED | The status bar names the build; check `BBCommit` before saying fixed | `SHIP/BLD/BB_BLD_003_A_MERGED_FIX_WAS_REPORTED_BEFORE_IT_WAS_INSTALLED.md` |
| BB-BLD-004 | FIXED | `bb_dock::set_icon` sets a transparent `dock.png` at launch | `SHIP/BLD/BB_BLD_004_THE_DOCK_DRAWS_A_TILE_BEHIND_A_BUNDLE_ICON.md` |
| BB-GAT-005 | FIXED | Read the state before the step; wait only after it | `SHIP/GAT/D1/S02/BB_GAT_005_A_TEST_WAITED_FOR_A_SEARCH_IT_HAD_NOT_STARTED.md` |
| BB-GAT-006 | FIXED | Stop the stale run; one gate on the finished tree | `SHIP/GAT/D1/S02/BB_GAT_006_A_WORKTREE_WAS_EDITED_WHILE_ITS_GATE_RAN.md` |
| BB-GAT-007 | FIXED | Build the tests after audit edits, before the gate | `SHIP/GAT/D1/S02/BB_GAT_007_AUDIT_FIXES_WENT_TO_THE_GATE_UNBUILT.md` |
| BB-ENV-002 | FIXED | One build job and one test thread locally; CI keeps 3 jobs | `SYS/ENV/BB_ENV_002_A_GATE_ON_EVERY_CORE_OVERHEATED_THE_MAC.md` |
| BB-PRC-008 | FIXED | A guard stops the session and waits for its thread | `SYS/PRC/S02/BB_PRC_008_A_DEBUG_TEST_RUN_OUTLIVED_ITS_TEST_BINARY.md` |
| BB-PRC-007 | FIXED | Worker and live window tests drain their server thread before returning | `SYS/PRC/S02/BB_PRC_007_A_ROSLYN_WORKER_TEST_LEFT_A_CHILD_RUNNING.md` |
| BB-PRC-009 | FIXED | A guard process on a pipe ends every owned group; a launch sweeps dead owners' records | `SYS/PRC/S03/BB_PRC_009_A_CHILD_GROUP_OUTLIVES_AN_OWNER_THAT_SKIPS_CLEANUP.md` |
| BB-PRC-010 | FIXED | Every `dotnet` from `bb_dotnet::no_servers` (own group, no server, no node); a guard refuses others | `SYS/PRC/S03/BB_PRC_010_A_TEST_FIXTURE_BUILD_LEFT_A_COMPILER_SERVER.md` |
| BB-GAT-008 | FIXED | List the variants; clippy before the gate | `SHIP/GAT/D1/S02/BB_GAT_008_A_TEST_WILDCARD_ARM_REACHED_THE_GATE_UNLINTED.md` |
| BB-GAT-009 | FIXED | Ask the adapter; assert the stock refusal and the patched goto | `SHIP/GAT/D1/S03/BB_GAT_009_A_PATCHED_LOCAL_ADAPTER_HID_A_CI_ONLY_BRANCH.md` |
| BB-GAT-010 | FIXED | Watchdog on every blocking test wait | `SHIP/GAT/D1/S03/BB_GAT_010_A_WINDOW_TEST_WAITED_WITH_NO_DEADLINE_THAT_COULD_FIRE.md` |
| BB-GAT-011 | FIXED | One escape helper keeps an escaped line break | `SHIP/GAT/D1/S03/BB_GAT_011_THE_LEXER_DROPPED_AN_ESCAPED_LINE_BREAK.md` |
| BB-GAT-012 | OBSERVED | Identical cargo messages listed once | `SHIP/GAT/D1/S03/BB_GAT_012_ONE_LOCAL_BUILD_JOB_HID_A_DUPLICATE_CI_ERROR.md` |
| BB-LSP-009 | FIXED | `Session::raw` asks again after -32801 within the deadline | `APP/LSP/S03/BB_LSP_009_A_CONTENT_MODIFIED_REPLY_WAS_SHOWN_AS_A_FAILURE.md` |
| BB-LSP-010 | FIXED | `apply` gets the answering server; the text is its name | `APP/LSP/S03/BB_LSP_010_A_FAILED_ANSWER_WAS_NAMED_AFTER_ROSLYN.md` |
| BB-LSP-011 | FIXED | No preview for an empty plan; `Nothing to rename here` | `APP/LSP/S03/BB_LSP_011_AN_EMPTY_RENAME_PLAN_OPENED_A_PREVIEW.md` |
| BB-LSP-013 | FIXED | `resync_open` reopens only the started servers' tabs; flush first | `APP/LSP/S04/BB_LSP_013_A_RESTART_SENT_EVERY_TAB_TO_EVERY_SERVER.md` |
| BB-ENV-003 | FIXED | Fallback PATH adds `~/.cargo/bin` | `SYS/ENV/BB_ENV_003_THE_FALLBACK_PATH_MISSED_RUSTUPS_FOLDER.md` |
| BB-GAT-013 | FIXED | Canonical root; `BACKBACK_REQUIRE_TOOLS` fails every missing-tool branch | `SHIP/GAT/D1/S04/BB_GAT_013_A_VARIANT_TESTS_REAL_TOOL_BRANCH_HAD_NEVER_RUN.md` |
| BB-GAT-014 | FIXED | Test thread forwards the real server's events (`try_recv`) | `SHIP/GAT/D1/S04/BB_GAT_014_A_REAL_SERVER_THREAD_WOKE_GPUIS_TEST_SCHEDULER.md` |
| BB-GAT-015 | FIXED | Session test configs start on their own `START` deadline; slow scripted start | `SHIP/GAT/D1/S04/BB_GAT_015_A_SHORT_REQUEST_DEADLINE_ALSO_BOUNDED_THE_SERVER_START.md` |
| BB-GAT-016 | OBSERVED | CI installs rust-analyzer, pyright, pytest; Tests set `BACKBACK_REQUIRE_TOOLS=1` | `SHIP/GAT/D1/S04/BB_GAT_016_CI_RAN_ONLY_THE_MISSING_TOOL_BRANCH.md` |
| BB-UIX-017 | FIXED | One reachability rule (`lives`) for the arrow and the press; optional `here` | `APP/UIX/D2/S05/BB_UIX_017_BACK_NEEDED_AN_OPEN_TAB_AND_ITS_ARROW_TRUSTED_A_NON_EMPTY_STACK.md` |
| BB-UIX-018 | FIXED | `open_failed` on both open error arms | `APP/UIX/D2/S05/BB_UIX_018_A_FAILED_OPEN_KEPT_THE_JUMP_THAT_WAITED_FOR_IT.md` |
| BB-UIX-019 | FIXED | `for_session` drops and names gone files | `APP/UIX/D2/S05/BB_UIX_019_THE_BREAKPOINT_STORE_OUTLIVED_ITS_FILE.md` |
| BB-UIX-020 | FIXED | `jump_to` words by the opened root | `APP/UIX/D2/S05/BB_UIX_020_A_PATH_THAT_DID_NOT_RESOLVE_WAS_ALWAYS_CALLED_REMOTE.md` |
| BB-UIX-021 | FIXED | `bb_root::project_root` per language, bounded walk | `APP/UIX/D2/S06/BB_UIX_021_A_FILE_ARGUMENT_LOOKED_ONLY_FOR_A_CSHARP_SOLUTION.md` |
| BB-UIX-022 | FIXED | Tab mark from `Lang::of_source`; menu bar per front window | `APP/UIX/D2/S06/BB_UIX_022_CSHARP_ONLY_CHROME_WAS_NOT_TIED_TO_THE_WINDOWS_LANGUAGES.md` |
| BB-UIX-023 | FIXED | `recent_heading` with the rows; `ScrollHandle` + `scroll_to_item` | `APP/UIX/D2/S06/BB_UIX_023_THE_START_PAGE_LIST_HAD_NO_SCROLL_HANDLE_AND_ITS_HEADING_SAT_IN_THE_HEADER.md` |
| BB-UIX-024 | FIXED | `CargoError::summary`; full text on hover | `APP/UIX/D2/S06/BB_UIX_024_A_TOOLS_WHOLE_STDERR_WAS_SHOWN_IN_A_NARROW_SECTION.md` |
| BB-UIX-025 | FIXED | `server_of(Lang)`, `Lang::of_project`, `Langs::file_mode`: one exhaustive rule each | `APP/UIX/D2/S07/BB_UIX_025_A_LANGUAGE_NEUTRAL_PATH_FELL_BACK_TO_CSHARP.md` |
| BB-UIX-026 | FIXED | Ticks = pick or `default_ticks`, never stored; v2 `picked` mark; chrome asks the active set | `APP/UIX/D2/S07/BB_UIX_026_AN_AUTO_DETECTED_LANGUAGE_SET_ACTED_AS_THE_USERS_CHOICE.md` |
| BB-GAT-017 | FIXED | Test-only items top-level `#[cfg(test)]` at the file's end; `.next_back()` | `SHIP/GAT/D2/S05/BB_GAT_017_A_TEST_ONLY_MODULE_IN_A_SOURCE_FILE_REACHED_THE_GATE_UNLINTED.md` |
| BB-GAT-018 | FIXED | Hold until released; relay drops the link; tests `wait_ended` | `SHIP/GAT/D2/S05/BB_GAT_018_A_TIMED_WALK_HOLD_AND_A_KEPT_SERVER_LINK_FAILED_UNDER_CI_LOAD.md` |
| BB-GAT-019 | FIXED | Probe matches the program only, never its own pid or arguments | `SHIP/GAT/D2/S05/BB_GAT_019_A_TEST_PROBE_MATCHED_ITS_OWN_COMMAND_LINE.md` |
| BB-GAT-020 | FIXED | Self-ending scripts hold at `wait:go` until the test saw the tree | `SHIP/GAT/D2/S05/BB_GAT_020_A_KILL_TEST_ACTED_ON_A_TIMER_BEFORE_ITS_PROCESSES_EXISTED.md` |
| BB-GAT-021 | OBSERVED | Stop on a failed setup wait; retain C# status, Roslyn log and process tree; isolate CI phase | `SHIP/GAT/D2/S06/BB_GAT_021_A_QUIT_TEST_WAITED_FOR_A_MISSING_ROSLYN_PROCESS.md` |
| BB-GAT-022 | OBSERVED | Drain pipes while waiting for the leader under a deadline; end its group before collecting output | `SHIP/GAT/D2/S06/BB_GAT_022_A_FULL_GATE_STALLED_IN_A_DOTNET_LIST_TEST.md` |
| BB-GAT-023 | OBSERVED | Walk nested view directories and check only Rust source files | `SHIP/GAT/D2/S06/BB_GAT_023_A_SOURCE_GUARD_READ_A_DIRECTORY_AS_A_FILE.md` |
| BB-GAT-024 | OBSERVED | Embed `_Harness` in test binaries and extract private copies | `SHIP/GAT/D2/S06/BB_GAT_024_FIXTURE_READ_DENIED_DURING_A_GATE_RERUN.md` |
| BB-PRF-009 | FIXED | The window opens at once; languages, menus, servers and tab colours follow the walk | `SYS/PRF/S03/BB_PRF_009_A_FIRST_OPEN_OF_A_MANY_FOLDER_TREE_STILL_WAITS_FOR_THE_WALK.md` |
| BB-UIX-027 | OBSERVED | Bound the query and scroll to its caret after edits | `APP/UIX/D2/S07/BB_UIX_027_A_FILTER_QUERY_OUTGREW_ITS_PANEL.md` |
