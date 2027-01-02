# bugs/bugfacing/C2

Cabinet of drawers D5 to D8; the hub-level `bb_INDEX.md` has the full table.

| Entry | What |
|---|---|
| `D5/` | shelves S16 to S19 |
| `D6/` | shelves S20 to S23 |
| `D7/` | shelves S24 to S27 |
| `D8/` | shelves S28 to S31 |

## Entries

| Id | Bug | Status | Cause | Fix | Path |
|---|---|---|---|---|---|
| BB-BUG-061 | An Apex project listed through an Apex CLI that cannot list | FIXED | app picked Apex by package, not by `apexTestkit.*` keys | yes | `D5/S16/BB_BUG_061_AN_APEX_PROJECT_LISTED_THROUGH_AN_APEX_CLI_THAT_CANNOT_LIST.md` |
| BB-BUG-062 | The tab bar hid tabs past its edge | FIXED | bar was `overflow_hidden`, no scroll, no reveal | yes | `D5/S16/BB_BUG_062_THE_TAB_BAR_HID_TABS_PAST_ITS_EDGE.md` |
| BB-BUG-063 | Dragging the pane divider selected the text under it | FIXED | the line's drag handler never asked where the press began | yes | `D5/S16/BB_BUG_063_DRAGGING_THE_PANE_DIVIDER_SELECTED_THE_TEXT_UNDER_IT.md` |
| BB-BUG-064 | Debug on a test was a placeholder that never debugged | FIXED | Debug never wired to the debugger; no attach | yes | `D5/S16/BB_BUG_064_DEBUG_ON_A_TEST_WAS_A_PLACEHOLDER_THAT_NEVER_DEBUGGED.md` |
| BB-BUG-065 | The gutter's ▶ never ran its test | FIXED | full name compared with the declared name | yes | `D5/S17/BB_BUG_065_THE_GUTTER_RUN_MARK_NEVER_RAN_ITS_TEST.md` |
| BB-BUG-066 | A debugged test never got its ✓ or ✕ | FIXED | the session stopped the run without reading its results | yes | `D5/S17/BB_BUG_066_A_DEBUGGED_TEST_NEVER_GOT_ITS_VERDICT.md` |
| BB-BUG-067 | Back did not return from a debugger step into another file | FIXED | a stop's jump was not recorded; keys only in the editor | yes | `D5/S17/BB_BUG_067_BACK_DID_NOT_RETURN_FROM_A_DEBUGGER_STEP.md` |
| BB-BUG-068 | Dragging the execution arrow was refused | FIXED | stock netcoredbg installed; its real test was vacuous | yes | `D5/S17/BB_BUG_068_DRAGGING_THE_EXECUTION_ARROW_WAS_REFUSED.md` |
| BB-BUG-069 | A click in the Find box fell through to the editor | FIXED | overlays did not occlude the editor under them | yes | `D5/S18/BB_BUG_069_A_CLICK_IN_THE_FIND_BOX_FELL_THROUGH_TO_THE_EDITOR.md` |
| BB-BUG-070 | The title bar zoomed twice on a double click | FIXED | every press started the system drag | yes | `D5/S18/BB_BUG_070_THE_TITLE_BAR_ZOOMED_TWICE_ON_A_DOUBLE_CLICK.md` |
| BB-BUG-071 | The arrow could not be dragged up in an async spec | OBSERVED | targets only on a statement's first line; one-line refusal | yes | `D5/S18/BB_BUG_071_THE_ARROW_COULD_NOT_BE_DRAGGED_UP_IN_AN_ASYNC_SPEC.md` |
| BB-BUG-072 | The hover showed a type for code that was not running | FIXED | the running code is the session's build | yes | `D5/S18/BB_BUG_072_THE_HOVER_SHOWED_A_TYPE_FOR_CODE_THAT_WAS_NOT_RUNNING.md` |
| BB-BUG-073 | VARIABLES did not say the file changed since the build | FIXED | same as BB-BUG-072: `x` was typed after the build | yes | `D5/S19/BB_BUG_073_VARIABLES_DID_NOT_SAY_THE_FILE_CHANGED_SINCE_THE_BUILD.md` |
| BB-BUG-074 | The editor's test menu opened below the test | FIXED | nearest test above, with no end | yes | `D5/S19/BB_BUG_074_THE_EDITORS_TEST_MENU_OPENED_BELOW_THE_TEST.md` |
| BB-BUG-075 | A Rust or Python tab was sent to Roslyn as C# | FIXED | one link for every file | yes | `D5/S19/BB_BUG_075_A_RUST_OR_PYTHON_TAB_WAS_SENT_TO_ROSLYN_AS_CSHARP.md` |
| BB-BUG-076 | Hover or F12 in a Rust file failed with content modified | FIXED | content modified shown as a failure | yes | `D5/S19/BB_BUG_076_HOVER_OR_F12_IN_A_RUST_FILE_FAILED_WITH_CONTENT_MODIFIED.md` |
| BB-BUG-077 | A failed Rust or Python request said C# server | FIXED | Roslyn's name in the failure text | yes | `D6/S20/BB_BUG_077_A_FAILED_RUST_OR_PYTHON_REQUEST_SAID_CSHARP_SERVER.md` |
| BB-BUG-078 | A Dock start without a shell PATH missed rust-analyzer | FIXED | fallback PATH without ~/.cargo/bin | yes | `D6/S20/BB_BUG_078_A_DOCK_START_WITHOUT_A_SHELL_PATH_MISSED_RUST_ANALYZER.md` |
| BB-BUG-079 | An empty rename said Renamed: 0 edits | FIXED | empty plan opened a preview | yes | `D6/S20/BB_BUG_079_AN_EMPTY_RENAME_SAID_RENAMED_0_EDITS.md` |
| BB-BUG-080 | Back stayed live and did nothing after its file's tab closed | FIXED | BB-UIX-017 | yes | `D6/S20/BB_BUG_080_BACK_STAYED_LIVE_AND_DID_NOTHING_AFTER_ITS_FILES_TAB_CLOSED.md` |
| BB-BUG-081 | A row into a deleted file named no file and left a jump waiting | FIXED | BB-UIX-018 | yes | `D6/S21/BB_BUG_081_A_ROW_INTO_A_DELETED_FILE_NAMED_NO_FILE_AND_LEFT_A_JUMP_WAITING.md` |
| BB-BUG-082 | A Debug start sent the breakpoints of a deleted file | FIXED | BB-UIX-019 | yes | `D6/S21/BB_BUG_082_A_DEBUG_START_SENT_THE_BREAKPOINTS_OF_A_DELETED_FILE.md` |
| BB-BUG-083 | Go to a deleted local file said "not on this machine" | FIXED | BB-UIX-020 | yes | `D6/S21/BB_BUG_083_GO_TO_A_DELETED_LOCAL_FILE_SAID_NOT_ON_THIS_MACHINE.md` |
| BB-BUG-084 | A Rust or Python file argument opened its own folder | FIXED | BB-UIX-021 | yes | `D6/S21/BB_BUG_084_A_RUST_OR_PYTHON_FILE_ARGUMENT_OPENED_ITS_OWN_FOLDER.md` |
| BB-BUG-085 | Every tab showed a C# mark | FIXED | BB-UIX-022 | yes | `D6/S22/BB_BUG_085_EVERY_TAB_SHOWED_A_CSHARP_MARK.md` |
| BB-BUG-086 | The C# and Debug menus showed without C# | FIXED | BB-UIX-022 | yes | `D6/S22/BB_BUG_086_THE_CSHARP_AND_DEBUG_MENUS_SHOWED_WITHOUT_CSHARP.md` |
| BB-BUG-087 | Start Page RECENT sat apart from its list and keys did not scroll | FIXED | BB-UIX-023 | yes | `D6/S22/BB_BUG_087_START_PAGE_RECENT_SAT_APART_FROM_ITS_LIST_AND_KEYS_DID_NOT_SCROLL.md` |
| BB-BUG-088 | A broken Cargo.toml filled the Explorer with cargo's error | FIXED | BB-UIX-024 | yes | `D6/S22/BB_BUG_088_A_BROKEN_CARGO_TOML_FILLED_THE_EXPLORER_WITH_CARGOS_ERROR.md` |
| BB-BUG-089 | A scratch folder showed in RECENT | OBSERVED | not a bug: RECENT lists every workspace opened; it still existed | no | `D6/S23/BB_BUG_089_A_SCRATCH_FOLDER_SHOWED_IN_RECENT.md` |
| BB-BUG-090 | A file of no language reached the C# server | FIXED | BB-UIX-025 | yes | `D6/S23/BB_BUG_090_A_FILE_OF_NO_LANGUAGE_REACHED_THE_C_SERVER.md` |
| BB-BUG-091 | Find in Files offered no Project in a Rust or Python window | FIXED | BB-UIX-025 | yes | `D6/S23/BB_BUG_091_FIND_IN_FILES_OFFERED_NO_PROJECT_IN_A_RUST_OR_PYTHON_WINDOW.md` |
| BB-BUG-092 | A rename and Cmd+N opened C# tabs in a Rust window | FIXED | BB-UIX-025 | yes | `D6/S23/BB_BUG_092_A_RENAME_AND_CMD_N_OPENED_C_TABS_IN_A_RUST_WINDOW.md` |
| BB-BUG-093 | A C# repo with .py files started pyright with no choice | FIXED | BB-UIX-026 | yes | `D7/S24/BB_BUG_093_A_CSHARP_REPO_WITH_PY_FILES_STARTED_PYRIGHT_WITH_NO_CHOICE.md` |
| BB-BUG-094 | dotnet build hosts ran hours after backback ended | FIXED | BB-PRC-009 | yes | `D7/S24/BB_BUG_094_DOTNET_BUILD_HOSTS_RAN_HOURS_AFTER_BACKBACK_ENDED.md` |
| BB-BUG-095 | A long Find title hid the close x and sideways scroll | OBSERVED | title overflow | yes | `D7/S24/BB_BUG_095_A_LONG_FIND_TITLE_HID_THE_CLOSE_X_AND_STOPPED_SIDEWAYS_SCROLL.md` |
| BB-BUG-096 | Esc did not close Find results after terminal focus | OBSERVED | panel focus | yes | `D7/S24/BB_BUG_096_ESC_DID_NOT_CLOSE_FIND_RESULTS_AFTER_THE_TERMINAL_HAD_THE_KEYS.md` |
| BB-BUG-097 | A long Tests filter hid its edit | OBSERVED | BB-UIX-027 | yes | `D7/S25/BB_BUG_097_A_LONG_TESTS_FILTER_HID_ITS_EDIT.md` |
| BB-BUG-098 | An unrestored Apex CLI was called too old | FIXED | one hint for every failed Apex list | yes | `D7/S25/BB_BUG_098_AN_UNRESTORED_APEX_CLI_WAS_CALLED_TOO_OLD.md` |
| BB-BUG-099 | A project never listed showed zero tests | FIXED | counts printed before a list | yes | `D7/S25/BB_BUG_099_A_PROJECT_NEVER_LISTED_SHOWED_ZERO_TESTS.md` |
| BB-BUG-100 | A right-click in an Apex spec opened no menu | FIXED | only `[Test]`/`[TestCase]` counted as tests | yes | `D7/S25/BB_BUG_100_A_RIGHT_CLICK_IN_AN_APEX_SPEC_OPENED_NO_MENU.md` |
| BB-BUG-101 | A test case id in the Tests filter showed no test | FIXED | rows matched the full name only | yes | `D7/S26/BB_BUG_101_A_TEST_CASE_ID_IN_THE_TESTS_FILTER_SHOWED_NO_TEST.md` |
| BB-BUG-102 | The Tests output box cut long lines and could not grow | FIXED | fixed-height box, vertical scroll only | yes | `D7/S26/BB_BUG_102_THE_TESTS_OUTPUT_BOX_CUT_LONG_LINES_AND_COULD_NOT_GROW.md` |
| BB-BUG-103 | C# was off on the first launch after an install | FIXED | a walk cut by its deadline read as "no C#" | yes | `D7/S26/BB_BUG_103_C_SHARP_WAS_OFF_ON_THE_FIRST_LAUNCH_AFTER_AN_INSTALL.md` |
| BB-BUG-104 | A typed filter hid its text and the open project showed nothing | FIXED | text box flex_1 beside a full-width hint; no no-match row | yes | `D7/S26/BB_BUG_104_A_TYPED_FILTER_HID_ITS_TEXT_AND_THE_OPEN_PROJECT_SHOWED_NOTHING.md` |
| BB-BUG-105 | A test added after the last build could not be found or run | FIXED | rows, filter and menu read a list from an older build | yes | `D7/S27/BB_BUG_105_A_TEST_ADDED_AFTER_THE_LAST_BUILD_COULD_NOT_BE_FOUND_OR_RUN.md` |
| BB-BUG-106 | The hover opened on spaces, strings and empty room | FIXED | hover asked at the nearest column, strings included | yes | `D7/S27/BB_BUG_106_THE_HOVER_OPENED_ON_SPACES_STRINGS_AND_EMPTY_ROOM.md` |
| BB-BUG-107 | A git switch left Roslyn and the tests on the old code | FIXED | reload took tabs and Explorer only, not Roslyn or tests | yes | `D7/S27/BB_BUG_107_A_GIT_SWITCH_LEFT_ROSLYN_AND_THE_TESTS_ON_THE_OLD_CODE.md` |
| BB-BUG-108 | A right-click in an unlisted test opened TESTS, not Run and Debug | FIXED | menu needed a listed test; else the panel opened | yes | `D7/S27/BB_BUG_108_A_RIGHT_CLICK_IN_AN_UNLISTED_TEST_OPENED_TESTS_NOT_RUN_AND_DEBUG.md` |
| BB-BUG-109 | A quick double click on back or forward zoomed the window | FIXED | AppKit owned the title bar region | yes | `D8/S28/BB_BUG_109_A_QUICK_DOUBLE_CLICK_ON_BACK_OR_FORWARD_ZOOMED_THE_WINDOW.md` |
| BB-BUG-110 | The output text could not be selected, or read in its small box | FIXED | plain lines with no selection, in a box as wide as the tool window | yes | `D8/S28/BB_BUG_110_THE_OUTPUT_TEXT_COULD_NOT_BE_SELECTED_OR_READ_IN_ITS_SMALL_BOX.md` |
| BB-BUG-111 | The last line of the terminal was cut off at a large font | FIXED | fixed 22-point title beside a font the user can change | yes | `D8/S28/BB_BUG_111_THE_LAST_LINE_OF_THE_TERMINAL_WAS_CUT_OFF_AT_A_LARGE_FONT.md` |
| BB-BUG-112 | A failed build said Build succeeded | FIXED | exit code never read; errors without a line dropped | yes | `D8/S28/BB_BUG_112_A_FAILED_BUILD_SAID_BUILD_SUCCEEDED.md` |
| BB-BUG-113 | A long query ran out of the Find box | FIXED | a flex row item never shrinks below one unbroken word | yes | `D8/S29/BB_BUG_113_A_LONG_QUERY_RAN_OUT_OF_THE_FIND_BOX.md` |
| BB-BUG-114 | A hover in an async lambda showed the type, not the value | FIXED | closure class taken for `this` | yes | `D8/S29/BB_BUG_114_A_HOVER_IN_AN_ASYNC_LAMBDA_SHOWED_THE_TYPE_NOT_THE_VALUE.md` |
| BB-BUG-115 | Debug covered the results of Find Usages | FIXED | Debug drawn before every result | yes | `D8/S29/BB_BUG_115_DEBUG_COVERED_THE_RESULTS_OF_FIND_USAGES.md` |
| BB-BUG-116 | The Find box text was black on a dark theme | FIXED | no text colour on the window root | yes | `D8/S29/BB_BUG_116_THE_FIND_BOX_TEXT_WAS_BLACK_ON_A_DARK_THEME.md` |
| BB-BUG-117 | A run from the editor ended with no sign of its result | FIXED | result drawn in TESTS and the output pane only | yes | `D8/S30/BB_BUG_117_A_RUN_FROM_THE_EDITOR_ENDED_WITH_NO_SIGN_OF_ITS_RESULT.md` |
| BB-BUG-118 | A typed field could not be selected or copied | FIXED | each field a plain string with its own key code | yes | `D8/S30/BB_BUG_118_A_TYPED_FIELD_COULD_NOT_BE_SELECTED_OR_COPIED.md` |
