# bugs/bugfix/C2

Cabinet of drawers D5 to D8; the hub-level `bb_INDEX.md` has the full table.

| Entry | What |
|---|---|
| `D5/` | shelves S16 to S19 |
| `D6/` | shelves S20 to S23 |
| `D7/` | shelves S24 to S27 |
| `D8/` | shelves S28 to S31 |

## Entries

| Id | Fix | Status | Proof | Path |
|---|---|---|---|---|
| BB-BUG-061 | `uses_apex` needs the workspace's `apexTestkit.*` keys; failed list names IDE mode | FIXED | unit + testkit tests, red first | `D5/S16/BB_BUG_061_AN_APEX_PROJECT_LISTED_THROUGH_AN_APEX_CLI_THAT_CANNOT_LIST.md` |
| BB-BUG-062 | Tab bar scrolls sideways; the active tab scrolls into sight on change | FIXED | window test, red first; 3 mutations red | `D5/S16/BB_BUG_062_THE_TAB_BAR_HID_TABS_PAST_ITS_EDGE.md` |
| BB-BUG-063 | A drag selects only when its press began on the text (`Lines::text_press`) | FIXED | window test, red first; mutation red | `D5/S16/BB_BUG_063_DRAGGING_THE_PANE_DIVIDER_SELECTED_THE_TEXT_UNDER_IT.md` |
| BB-BUG-064 | Debug a test: paused test host, netcoredbg attaches with the breakpoints | FIXED | real session test + window test | `D5/S16/BB_BUG_064_DEBUG_ON_A_TEST_WAS_A_PLACEHOLDER_THAT_NEVER_DEBUGGED.md` |
| BB-BUG-065 | Compare the method's own name in `test_marks::target` | FIXED | window test (▶ runs, right-click menu) | `D5/S17/BB_BUG_065_THE_GUTTER_RUN_MARK_NEVER_RAN_ITS_TEST.md` |
| BB-BUG-066 | After a debugged test ends, read its TRX and record the results as a run's | FIXED | window test, red by mutation | `D5/S17/BB_BUG_066_A_DEBUGGED_TEST_NEVER_GOT_ITS_VERDICT.md` |
| BB-BUG-067 | A stop in another file records the place it leaves; Back / Forward work from any focus | FIXED | window test, red by mutation | `D5/S17/BB_BUG_067_BACK_DID_NOT_RETURN_FROM_A_DEBUGGER_STEP.md` |
| BB-BUG-068 | Install the patched netcoredbg; the Set Next test keeps its fixture folder alive | FIXED | real adapter test, was Elapsed, now green | `D5/S17/BB_BUG_068_DRAGGING_THE_EXECUTION_ARROW_WAS_REFUSED.md` |
| BB-BUG-069 | The Find box, popups and menus occlude what is under them | FIXED | window test, red with the title bar | `D5/S18/BB_BUG_069_A_CLICK_IN_THE_FIND_BOX_FELL_THROUGH_TO_THE_EDITOR.md` |
| BB-BUG-070 | Press once then move to drag; a double click zooms once | FIXED | `a_double_click_zooms_once_and_only_a_moved_press_drags` | `D5/S18/BB_BUG_070_THE_TITLE_BAR_ZOOMED_TWICE_ON_A_DOUBLE_CLICK.md` |
| BB-BUG-071 | A dropped line means its statement; refusals said twice | OBSERVED | `a_line_inside_a_statement_means_that_statement` | `D5/S18/BB_BUG_071_THE_ARROW_COULD_NOT_BE_DRAGGED_UP_IN_AN_ASYNC_SPEC.md` |
| BB-BUG-072 | Stale file: the hover says so, never the server's type | FIXED | `a_file_changed_since_the_debug_build_says_so` | `D5/S18/BB_BUG_072_THE_HOVER_SHOWED_A_TYPE_FOR_CODE_THAT_WAS_NOT_RUNNING.md` |
| BB-BUG-073 | Stale file: VARIABLES and the status say so | FIXED | `a_file_changed_since_the_debug_build_says_so` | `D5/S19/BB_BUG_073_VARIABLES_DID_NOT_SAY_THE_FILE_CHANGED_SINCE_THE_BUILD.md` |
| BB-BUG-074 | Menu only within the test method's span | FIXED | `a_right_click_outside_a_test_method_opens_no_test_menu` | `D5/S19/BB_BUG_074_THE_EDITORS_TEST_MENU_OPENED_BELOW_THE_TEST.md` |
| BB-BUG-075 | One router by file language | FIXED | `every_request_reaches_only_the_server_of_its_file_s_language` | `D5/S19/BB_BUG_075_A_RUST_OR_PYTHON_TAB_WAS_SENT_TO_ROSLYN_AS_CSHARP.md` |
| BB-BUG-076 | Ask again after -32801 within the deadline (`Session::raw`) | FIXED | `a_content_modified_reply_is_asked_again_and_the_hover_arrives` + real rust-analyzer 8 of 8 | `D5/S19/BB_BUG_076_HOVER_OR_F12_IN_A_RUST_FILE_FAILED_WITH_CONTENT_MODIFIED.md` |
| BB-BUG-077 | The failure names the server that answered | FIXED | `a_failed_answer_names_the_server_that_failed_not_roslyn` | `D6/S20/BB_BUG_077_A_FAILED_RUST_OR_PYTHON_REQUEST_SAID_CSHARP_SERVER.md` |
| BB-BUG-078 | Fallback PATH adds `~/.cargo/bin` | FIXED | `the_fallback_path_finds_rust_analyzer_where_rustup_installs_it` + Dock readback | `D6/S20/BB_BUG_078_A_DOCK_START_WITHOUT_A_SHELL_PATH_MISSED_RUST_ANALYZER.md` |
| BB-BUG-079 | No preview for an empty plan; `Nothing to rename here` | FIXED | `a_rename_with_no_edit_says_so_and_opens_no_preview` | `D6/S20/BB_BUG_079_AN_EMPTY_RENAME_SAID_RENAMED_0_EDITS.md` |
| BB-BUG-080 | Reachable = tab open or file on disk; press and arrow share it; no-tab press goes; gone files named | FIXED | model + mouse/keys window tests, red first | `D6/S20/BB_BUG_080_BACK_STAYED_LIVE_AND_DID_NOTHING_AFTER_ITS_FILES_TAB_CLOSED.md` |
| BB-BUG-081 | `open_failed`: drop waiting jumps, `Cannot open <name>: <error>` | FIXED | `a_places_row_reopens_its_closed_file_and_a_deleted_one_says_why_and_leaves_no_jump` red first | `D6/S21/BB_BUG_081_A_ROW_INTO_A_DELETED_FILE_NAMED_NO_FILE_AND_LEFT_A_JUMP_WAITING.md` |
| BB-BUG-082 | `for_start`: drop and name a deleted file's breakpoints | FIXED | `a_deleted_files_breakpoints_are_not_sent_and_are_dropped_and_named` red first | `D6/S21/BB_BUG_082_A_DEBUG_START_SENT_THE_BREAKPOINTS_OF_A_DELETED_FILE.md` |
| BB-BUG-083 | `jump_to`: under the root -> `the file no longer exists` | FIXED | `a_test_rows_go_to_reopens_its_closed_file_and_a_deleted_one_says_why` red first | `D6/S21/BB_BUG_083_GO_TO_A_DELETED_LOCAL_FILE_SAID_NOT_ON_THIS_MACHINE.md` |
| BB-BUG-084 | `bb_root::project_root`: the file's language's root, bounded walk | FIXED | `a_rust_or_python_file_argument_roots_at_its_project` red first | `D6/S21/BB_BUG_084_A_RUST_OR_PYTHON_FILE_ARGUMENT_OPENED_ITS_OWN_FOLDER.md` |
| BB-BUG-085 | `lang_mark`: the tab's mark from `Lang::of_source` | FIXED | `each_tab_shows_its_own_files_language_mark` red first | `D6/S22/BB_BUG_085_EVERY_TAB_SHOWED_A_CSHARP_MARK.md` |
| BB-BUG-086 | `menus(csharp)` + `follow_languages` on activation | FIXED | `the_csharp_and_debug_menus_show_only_while_csharp_is_active` red first | `D6/S22/BB_BUG_086_THE_CSHARP_AND_DEBUG_MENUS_SHOWED_WITHOUT_CSHARP.md` |
| BB-BUG-087 | `recent_heading` above the rows; `ScrollHandle` + `scroll_to_item` | FIXED | `the_recent_heading_sits_directly_above_its_list`, `the_last_row_scrolls_into_view_by_keys_and_by_wheel` red first | `D6/S22/BB_BUG_087_START_PAGE_RECENT_SAT_APART_FROM_ITS_LIST_AND_KEYS_DID_NOT_SCROLL.md` |
| BB-BUG-088 | `CargoError::summary` one line; full text on hover | FIXED | `a_broken_cargo_toml_shows_one_short_line_and_the_full_text_on_hover` red first | `D6/S22/BB_BUG_088_A_BROKEN_CARGO_TOML_FILLED_THE_EXPLORER_WITH_CARGOS_ERROR.md` |
| BB-BUG-090 | `server_of(Lang)` + `server_for` -> `Option` | FIXED | `a_file_of_no_language_reaches_no_server_in_a_window_of_all_three` red first | `D6/S23/BB_BUG_090_A_FILE_OF_NO_LANGUAGE_REACHED_THE_C_SERVER.md` |
| BB-BUG-091 | `Lang::of_project` for both places paths | FIXED | `find_in_files_offers_each_cargo_crate_as_a_project` red first | `D6/S23/BB_BUG_091_FIND_IN_FILES_OFFERED_NO_PROJECT_IN_A_RUST_OR_PYTHON_WINDOW.md` |
| BB-BUG-092 | `Langs::file_mode` for rename loads and `new_file` | FIXED | `a_rust_rename_opens_the_closed_file_it_edits_with_rust_colours` red first | `D6/S23/BB_BUG_092_A_RENAME_AND_CMD_N_OPENED_C_TABS_IN_A_RUST_WINDOW.md` |
| BB-BUG-093 | `default_ticks` drops Python; only a pick is saved (store v2 `picked`); unticked Python hidden window-wide | FIXED | `a_csharp_and_python_folder_with_no_saved_choice_starts_no_pyright_process` red first | `D7/S24/BB_BUG_093_A_CSHARP_REPO_WITH_PY_FILES_STARTED_PYRIGHT_WITH_NO_CHOICE.md` |
| BB-BUG-094 | A guard process ends every owned group however backback ends; launch sweep of dead owners' records | FIXED | `no_orphan_servers` 5 red at 5ad7d19 | `D7/S24/BB_BUG_094_DOTNET_BUILD_HOSTS_RAN_HOURS_AFTER_BACKBACK_ENDED.md` |
| BB-BUG-095 | Clip long Find title and keep close x in view | OBSERVED | red-first window test | `D7/S24/BB_BUG_095_A_LONG_FIND_TITLE_HID_THE_CLOSE_X_AND_STOPPED_SIDEWAYS_SCROLL.md` |
| BB-BUG-096 | Panel mouse-down takes focus for Esc | OBSERVED | red-first window test | `D7/S24/BB_BUG_096_ESC_DID_NOT_CLOSE_FIND_RESULTS_AFTER_THE_TERMINAL_HAD_THE_KEYS.md` |
| BB-BUG-097 | Bound and scroll Tests filter text | OBSERVED | red-first window test and scroll mutant | `D7/S25/BB_BUG_097_A_LONG_TESTS_FILTER_HID_ITS_EDIT.md` |
| BB-BUG-098 | Failed Apex list picks its hint from the output: restore, else IDE mode | FIXED | testkit test, red first | `D7/S25/BB_BUG_098_AN_UNRESTORED_APEX_CLI_WAS_CALLED_TOO_OLD.md` |
| BB-BUG-099 | Project row shows counts only when it holds listed tests | FIXED | unit test, red first | `D7/S25/BB_BUG_099_A_PROJECT_NEVER_LISTED_SHOWED_ZERO_TESTS.md` |
| BB-BUG-100 | One test-attribute rule with `ApexTest`, xUnit and MSTest | FIXED | unit + window tests, red first | `D7/S25/BB_BUG_100_A_RIGHT_CLICK_IN_AN_APEX_SPEC_OPENED_NO_MENU.md` |
| BB-BUG-101 | The filter's search names tests by their head | FIXED | unit + window tests | `D7/S26/BB_BUG_101_A_TEST_CASE_ID_IN_THE_TESTS_FILTER_SHOWED_NO_TEST.md` |
| BB-BUG-102 | Drag handle, sideways scroll, Open in tab | FIXED | window tests, red first | `D7/S26/BB_BUG_102_THE_TESTS_OUTPUT_BOX_CUT_LONG_LINES_AND_COULD_NOT_GROW.md` |
| BB-BUG-103 | A cut walk counts ticked languages present | FIXED | unit test, red first | `D7/S26/BB_BUG_103_C_SHARP_WAS_OFF_ON_THE_FIRST_LAUNCH_AFTER_AN_INSTALL.md` |
| BB-BUG-104 | Text keeps its width, search icon, no-match row | FIXED | window test, red first, 3 mutations | `D7/S26/BB_BUG_104_A_TYPED_FILTER_HID_ITS_TEXT_AND_THE_OPEN_PROJECT_SHOWED_NOTHING.md` |
| BB-BUG-105 | Out-of-date row with Build, named search message, right-click status | FIXED | unit + 2 window tests, red first | `D7/S27/BB_BUG_105_A_TEST_ADDED_AFTER_THE_LAST_BUILD_COULD_NOT_BE_FOUND_OR_RUN.md` |
| BB-BUG-106 | Hover only on a word of code under the mouse | FIXED | window test, 2 mutations | `D7/S27/BB_BUG_106_THE_HOVER_OPENED_ON_SPACES_STRINGS_AND_EMPTY_ROOM.md` |
| BB-BUG-107 | Reload on a git HEAD move + C# > Reload Project | FIXED | unit + window test, 2 mutations | `D7/S27/BB_BUG_107_A_GIT_SWITCH_LEFT_ROSLYN_AND_THE_TESTS_ON_THE_OLD_CODE.md` |
| BB-BUG-108 | Menu and ▶ name the test from its source; result kept, project listed after | FIXED | window + unit test, 2 mutations | `D7/S27/BB_BUG_108_A_RIGHT_CLICK_IN_AN_UNLISTED_TEST_OPENED_TESTS_NOT_RUN_AND_DEBUG.md` |
| BB-BUG-109 | The window owns its title bar clicks | FIXED | unit test, 1 mutation | `D8/S28/BB_BUG_109_A_QUICK_DOUBLE_CLICK_ON_BACK_OR_FORWARD_ZOOMED_THE_WINDOW.md` |
| BB-BUG-110 | Output pane across the window with a mouse selection | FIXED | window tests, mutations | `D8/S28/BB_BUG_110_THE_OUTPUT_TEXT_COULD_NOT_BE_SELECTED_OR_READ_IN_ITS_SMALL_BOX.md` |
| BB-BUG-111 | Rows counted under the real title height | FIXED | window test, 1 mutation | `D8/S28/BB_BUG_111_THE_LAST_LINE_OF_THE_TERMINAL_WAS_CUT_OFF_AT_A_LARGE_FONT.md` |
| BB-BUG-112 | Exit code read, errors without a line listed | FIXED | 2 unit tests, red first | `D8/S28/BB_BUG_112_A_FAILED_BUILD_SAID_BUILD_SUCCEEDED.md` |
| BB-BUG-113 | One pair of cut text pieces around every caret | FIXED | 2 window tests, red first | `D8/S29/BB_BUG_113_A_LONG_QUERY_RAN_OUT_OF_THE_FIND_BOX.md` |
| BB-BUG-114 | netcoredbg patch: one more step to the real `this` | FIXED | netcoredbg suite case, old debugger fails | `D8/S29/BB_BUG_114_A_HOVER_IN_AN_ASYNC_LAMBDA_SHOWED_THE_TYPE_NOT_THE_VALUE.md` |
| BB-BUG-115 | The last one asked for is in front; a button goes back | FIXED | 3 window tests, 1 mutation | `D8/S29/BB_BUG_115_DEBUG_COVERED_THE_RESULTS_OF_FIND_USAGES.md` |
| BB-BUG-116 | The window root takes the theme | FIXED | unit test, all themes | `D8/S29/BB_BUG_116_THE_FIND_BOX_TEXT_WAS_BLACK_ON_A_DARK_THEME.md` |
| BB-BUG-117 | The status bar and the gutter say the result | FIXED | 4 tests, off-screen pictures | `D8/S30/BB_BUG_117_A_RUN_FROM_THE_EDITOR_ENDED_WITH_NO_SIGN_OF_ITS_RESULT.md` |
| BB-BUG-118 | One text box, `TextLine`, for every typed field | FIXED | `bb_line::tests`: keys and mouse in every field | `D8/S30/BB_BUG_118_A_TYPED_FIELD_COULD_NOT_BE_SELECTED_OR_COPIED.md` |
