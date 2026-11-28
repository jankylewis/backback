# Evidence index — paths only; no logs with secrets or personal paths

| Id | Status | Artifact |
|---|---|---|
| BB-BLD-002 | FIXED | `docs/plan/readback/V1/BBEOD07/` |
| BB-CIP-001 | FIXED | Runs 41273164163 (red), 41325098190 (Roslyn green, Apex CLI red) and the BBEOD07-CI2 PR run |
| BB-CIP-002 | FIXED | Run 41323338161 (queued, cancelled) |
| BB-PRF-001 | FIXED | `docs/plan/bench/BBEOD02/` |
| BB-BUG-003 | FIXED | PR #9 description and its no-MCP screenshot |
| BB-BUG-005 | FIXED | `docs/plan/readback/FIXES/S02/BBEOD12/` (captures + pixel diff) |
| BB-BUG-007 | OBSERVED | `docs/plan/readback/FIXES/S02/BBEOD12/bb_READBACK.md` (End did not move) |

Capture next time: the build time of the binary that was read back.
| BB-LSP-003 | OPEN | `docs/plan/readback/FIXES/S01/BBEOD03/STATE_LOG.txt`; BBEOD35 window test log (`lsp003` lines) |
| BB-BUG-001 | FIXED | `docs/plan/readback/FIXES/S01/BBEOD10/WINDOW_ON_SCREEN.txt` |
| BB-BUG-007 | FIXED | `docs/plan/readback/FIXES/S01/BBEOD10/STATE_LOG.txt` |
| BB-PRC-001 | FIXED | `docs/plan/readback/FIXES/S01/BBEOD08/QUIT_CHECK.txt` |
| BB-LSP-004 | FIXED | CI runs 41329770963 (red) and 41329776988 (green), same commit |
| BB-BUG-006 | FIXED | `docs/plan/readback/FIXES/S02/BBEOD13/FINDER_LAUNCH.png` |
| BB-BUG-002 | FIXED | `docs/plan/readback/FIXES/S02/BBEOD14/bb_READBACK.md` |
| BB-PRC-002 | FIXED | `docs/plan/readback/FIXES/S02/BBEOD13/PART2_STATE_LOG.txt` |
| BB-PRF-002 | FIXED | `docs/plan/bench/BBEOD06/GOTO.md` |
| BB-LSP-005 | FIXED | CI run 41501823925 (red, PR #30) |
| BB-CIP-003 | FIXED | CI run 41510600740 (red, PR #33) |
| BB-CIP-004 | FIXED | Runs 42079599220 (no runner, then rerun green) and 42079606160 (green), PR #88 |
| BB-GAT-001 | FIXED | CI run 41532817663 (red, PR #39) |
| BB-GAT-002 | FIXED | CI run 42191585967 (7 bb-dap red, 4 workers); local repro 5/11 red, after fix 40/40 |
| BB-GAT-003 | FIXED | PR #97 CI run: `discovered=0 loading=1` after a 6 s sleep, first frame 2.9 s |
| BB-GAT-004 | FIXED | Local gate: `menus_go_app_then_file_then_view_as_on_every_mac` 8 vs 7, suites=53 passed=558 failed=1 |
| BB-CIP-005 | FIXED | PR #97: `OPEN` printed, worktree removed; restored from `daf397d` on origin |
| BB-PRC-007 | FIXED | PR #93 and run 44701010716 nextest `LEAK`; BBEOD42 local LEAK then 3 clean runs (fleet `evidence/BBEOD42_READY.md`) |
| BB-PRF-005 | FIXED | MbTx process tree at idle (launcher 49 MB); 3+3 runs; `bb probe` hover x10 A/B |
| BB-PRF-006 | FIXED | MbTx `find_bench` A/B, 3 rounds x 7 runs, 4 queries; `tests/parallel.rs` |
| BB-PRF-007 | FIXED | `docs/plan/bench/bb_GENERAL/RERUNS/BBEOD36_LANG_NO_REGRESSION.md`: base/master/fix A/B, 5 of each after a warm-up |
| BB-BUG-010 | FIXED | Byte dumps before/after in `hubs/bugs/bugfix/C1/D1/S03/BB_BUG_010_*.md` |
| BB-BUG-011 | FIXED | Sweep bytes before the fix in `hubs/bugs/bugfacing/C1/D1/S03/BB_BUG_011_*.md` |
| BB-BUG-012 | FIXED | Sweep states before the fix in `hubs/bugs/bugfacing/C1/D1/S03/BB_BUG_012_*.md` |
| BB-DAP-001 | FIXED | The raw `exceptionInfo` reply in `docs/plan/readback/V2/BBEOD19/bb_READBACK.md` |
| BB-LSP-006 | FIXED | Gate log 2026-11-03 (`bb_gate.cHCf6V358z`, local temp): `restored : false after 120.0s` with `Restore complete` in the run log; mechanism quoted in the reason page |
| BB-BUG-008 | FIXED | `docs/plan/readback/FIXES/S04/BB_BUG_008/bb_READBACK.md` |
| BB-BUG-009 | FIXED | `docs/plan/readback/FIXES/S04/BB_BUG_009/bb_READBACK.md` |
| BB-ENV-001 | FIXED | The BB-BUG-008 and BB-BUG-009 readbacks above |
| BB-UIX-004 | FIXED | The BB-BUG-010 byte dumps above |
| BB-UIX-005 | FIXED | The BB-BUG-011 and BB-BUG-012 sweeps above |
| BB-BUG-013 | FIXED | `docs/plan/readback/V2/SWEEP01/bb_READBACK.md` (the headmate's screenshot described; `state` with `scroll_x` on the real file) |
| BB-UIX-006 | FIXED | The BB-BUG-013 readback above |
| BB-BUG-014 | FIXED | Sweep C2 bytes before, the rerun after, in `docs/plan/readback/V2/SWEEP01/bb_READBACK.md` |
| BB-BUG-015 | FIXED | Sweep E1 and E2 bytes before, the rerun after, in `docs/plan/readback/V2/SWEEP01/bb_READBACK.md` |
| BB-UIX-007 | FIXED | The BB-BUG-014 and BB-BUG-015 sweeps above |
| BB-BUG-016 | FIXED | Sweep 2 G1 bytes before, the rerun after, in `docs/plan/readback/V2/SWEEP01/bb_READBACK.md` |
| BB-BUG-017 | FIXED | Sweep 2 G8 bytes before, the rerun after, in `docs/plan/readback/V2/SWEEP01/bb_READBACK.md` |
| BB-UIX-008 | FIXED | The BB-BUG-016 and BB-BUG-017 sweeps above |
| BB-BUG-018 | FIXED | Sweep 3 H6 bytes before (`HalfHalve`) and after, in `docs/plan/readback/V2/SWEEP01/bb_READBACK.md` |
| BB-BUG-019 | OPEN | Sweep 3 H6 states in `docs/plan/readback/V2/SWEEP01/bb_READBACK.md`: `problems=11` three times after the rename, `0` on a fresh load; `dotnet build` clean |
| BB-UIX-009 | FIXED | The BB-BUG-018 sweep above |
| BB-BUG-061 | FIXED | Reproduced outside the app: the pinned `apex` tool on a listing stub printed `dotnet test <stub> ... --no-build` then MSB4057; `apex --help` lists no `--list`, `--json` or `--specs` (bugfacing entry) |
| BB-BUG-062 | FIXED | Window test `the_active_tab_scrolls_into_sight_and_the_wheel_brings_the_first_back`: red on master (active last tab out of sight), green after; headmate screenshot 2026-11-10 |
| BB-GAT-005 | FIXED | Local run: `the search did not end` after 60 s, then 4 passed in 0.55 s with the read moved before Enter |
| BB-GAT-006 | FIXED | Stale gate: `fmt rc=0`, `clippy rc=101` after mid-run edits; the rerun on the finished tree is in PR #103 |
| BB-GAT-007 | FIXED | Unbuilt audit fixes: `clippy rc=101`, `tests: none run`; then the View menu count (BB-GAT-004); third gate green in PR #109 |
| BB-ENV-002 | FIXED | Headmate report 2026-11-11 mid-gate; 1-worker gates green at 578 and 581 passed |
| BB-BUG-063 | FIXED | Headmate screen video 2026-11-11 (not kept: it shows credentials); window test red on master with a 37-char selection |
| BB-BUG-064 | FIXED | Headmate screenshot 2026-11-11; `debugging_a_test_stops_on_a_breakpoint_inside_it` stopped in `Hits` with n = 41 |
| BB-LSP-008 | FIXED | CI run 42966229802 (PR #107) failed at 10.98 s; alone on master 3 of 3 passed; BBEOD35 timings in the failfix |
| BB-BLD-004 | FIXED | Dock capture of the PR #110 bundle; contact sheet `docs/release/bb_assets/bb_mascot/previews/CONTACT_SHEET.png` |
| BB-PRC-008 | FIXED | `a_dropped_debug_test_session_leaves_no_test_run` (red with an empty drop); matemaster report 2026-11-18 |
| BB-PRC-009 | FIXED | `no_orphan_servers` red/green process lists (fleet `evidence/BBEOD42_READY.md`); matemaster report 2026-11-20 |
| BB-PRC-010 | FIXED | `no_servers` RED/GREEN Roslyn log lines and process lists, mutants (fleet `evidence/BBEOD43_READY.md`) |
| BB-GAT-020 | FIXED | CI run 44768652825; local slow-build red then green (fleet `evidence/BBEOD42_READY.md`) |
| BB-GAT-021 | OBSERVED | CI 45985075288 failed setup 240.440 s; CI 46175780853 failed setup 240.239 s and logged MEF cache file already exists; branch gate 374/0 in 3 suites, orphan suite 11/11; CI rerun pending |
| BB-GAT-022 | OBSERVED | PR #133 gate interrupted after 7 min; pipe-retaining child watchdog RED in 1.01 s before fix, runner tests 3/3 GREEN; isolated list reached missing Apex CLI check; v1 prep full gate 769/6 after idle list test was stopped |
| BB-GAT-024 | OBSERVED | BB-GAT-022 gate 611/11: seven fixture EPERM, four absent Apex; sandbox RED/GREEN/RED/GREEN. Rebase follow-up guard RED with `.editorconfig` omitted, GREEN restored; first gate 534/13 (four guard path failures), second 538/9 (all absent Apex); four guard copies GREEN, fmt/Clippy/sweep/audit pass |
| BB-BUG-070 | FIXED | Headmate screen recording 2026-11-18 (12 s, not in the repo); `a_double_click_zooms_once_and_only_a_moved_press_drags` |
| BB-BUG-071 | OBSERVED | Live DAP probes 2026-11-18 (launch, attach, NUnit test host; targets only on statement-start lines); `set_next_moves_up_inside_an_async_spec_and_its_late_local_shows` |
| BB-BUG-072 | FIXED | `a_file_changed_since_the_debug_build_says_so`; `x` = 1 evaluated live in `set_next_moves_up_inside_an_async_spec_and_its_late_local_shows` |
| BB-BUG-073 | FIXED | Same tests as BB-BUG-072 (`vars-stale` row; `x` listed after an await) |
| BB-BUG-074 | FIXED | `a_right_click_outside_a_test_method_opens_no_test_menu` red before the fix |
| BB-BUG-075 | FIXED | `every_request_reaches_only_the_server_of_its_file_s_language` red under the old one-link `send` |
| BB-GAT-010 | FIXED | `a_blocked_wait_ends_the_run_at_its_deadline_naming_what_it_waited_for` red on the stub, green with the watchdog |
| BB-GAT-011 | FIXED | `every_literal_and_comment_keeps_its_line_breaks` red before, green after; gate log line `failed=1` |
| BB-GAT-012 | OBSERVED | `the_same_error_from_the_lib_and_its_test_build_lists_once` red before, green after; PR #116 CI log (2 red); `-j1` vs `-j2` count on the fixture |
| BB-LSP-009 | FIXED | real rust-analyzer live test 1 of 6 red before, 8 of 8 after; `settle.rs` red/green; BBEOD29 READY evidence |
| BB-LSP-010 | FIXED | `a_failed_answer_names_the_server_that_failed_not_roslyn` red (`C# server: request timed out`) then green; BBEOD29 READY evidence |
| BB-LSP-011 | FIXED | real-pyright window test status `Renamed: 0 edits in 0 files`; window test red/green; BBEOD29 READY evidence |
| BB-LSP-012 | ACCEPTED | real rust-analyzer window test: `Cargo.lock` added, no `target/`; `analysis-stats` wrote none; BBEOD29 READY evidence |
| BB-LSP-013 | FIXED | `a_roslyn_restart_reopens_only_the_csharp_tabs` red (2 `already open`) then green on real servers; mutations; BBEOD39 READY evidence |
| BB-ENV-003 | FIXED | Dock readback (`env -i`, launchd PATH, failing shell): `rust_server_status=` missing before, Ready after; BBEOD29 READY evidence |
| BB-GAT-013 | FIXED | `bb_tools.rs` red with `/private/var/...` paths on first real pyright; green with canonical root; BBEOD29 READY evidence |
| BB-GAT-014 | FIXED | 3 of 3 live window runs panicked `Detected activity on thread`; 3 of 3 green after; BBEOD29 READY evidence |
| BB-GAT-008 | FIXED | Again in BBEOD29: `similar_names` (`line` beside `live`) in a new window test; full gate red at clippy only (701 passed); clippy run alone before the rerun. Again in BBEOD43: `unwrap_used` in helpers of a new `tests/` file outside `#[cfg(test)]`; gate red at clippy only (783 passed), green after wrapping |
| BB-GAT-015 | FIXED | PR #118 CI run 44444581357 panic at `settle.rs:93`; local red with 2.5 s scripted start on the request deadline, green after |
| BB-GAT-016 | OBSERVED | master CI run 44555640505: pyright session 0.019 s, pyright check 0.024 s (hint branch); local 13/13 real with CI PATH; no-pytest venv red with the switch |
| BB-UIX-017 | FIXED | BBEOD30 RED run: 5 history tests red at bb82de2 logic (Hop { to: None } with no tab; deleted file not skipped); green after; mutations M1-M4, M8, M9 killed; `state/fleet/backback/evidence/BBEOD30_READY.md` (agentfarm) |
| BB-UIX-018 | FIXED | BBEOD30 RED run: places family test red with `file path: No such file or directory (os error 2)`; mutations M5-M7 killed |
| BB-UIX-019 | FIXED | BBEOD31 RED run: unit test red with the send-all rule (B.cs sent); no-status mutation killed by the view test |
| BB-UIX-020 | FIXED | BBEOD31 RED run: go-to test red at 6f40103 (`not on this machine`); always-gone mutation killed |
| BB-GAT-017 | FIXED | BBEOD36 gate run 1 log (local, not kept in the repo): clippy rc=101 at `langs.rs:120` and `early_walk.rs:16`, `bb-kmap` views 3 passed 1 failed; runs 2-3 green 730/733 passed; BBEOD36 READY evidence |
| BB-PRF-008 | ACCEPTED | `docs/plan/bench/bb_GENERAL/RERUNS/BBEOD37_BINARY_SIZE_AND_DNAAX.md` section 1: linker-map sums by crate, `aa1d223` vs `243c495`; signed sizes vs the BBEOD36 bundles |
| BB-PRF-009 | FIXED | `docs/plan/bench/bb_GENERAL/RERUNS/BBEOD37_BINARY_SIZE_AND_DNAAX.md` section 2: dna-ax first frame 184 vs 350 ms (saved choice 184 vs 184); `detect` 229 ms, 4,873 folders; fix: `docs/plan/bench/bb_GENERAL/RERUNS/BBEOD38_FIRST_FRAME_NO_WAIT.md` |
