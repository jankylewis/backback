# Backback progress

- BB-GAT-021 (`bbeod-gat-021-quit-setup`, 2026-11-29): CI runs 45985075288 and 46175780853 stopped in orphan quit setup after 240 s; run 2 logged a shared Roslyn MEF cache collision with four nextest workers. Setup captures statuses, server logs and owned process tree; failed waits end setup; CI isolates the orphan binary. Gates 1-2: 373/0 tests, Clippy reds corrected. Gate 3: 372/1, Rust absent after 30 s. Gate 4: 372/1, Python still starting after F5. Full-fixture scripts now await side server readiness before action; revised orphan suite 11/11, readiness unit 1/1. Rebased onto PR #137; final gate green: 3 suites, 374/0, fmt/Clippy/sweep/audit zero. CI pending.
- BB-GAT-022 (`bbeod-gat-022-list-stall`, READY with gate red): `no_servers::run` waited on output pipes before ending its exited child's group. Bounded watchdog RED in 1.01 s, mutation RED, runner 3/3 GREEN. Direct scratch `bb test list --backend dotnet` returned 6 specs in 1029 ms. Final gate: fmt, Clippy, sweep, audit pass; 611 passed, 11 failed in 41 suites (9 missing private Apex CLI; 2 fixture `read_dir` permission failures that pass alone, BB-GAT-024 OPEN). No full green gate verdict.
- BBEOD07 release prep (`bbeod-07-release-prep`, 2026-11-29): rebased onto `origin/master` `017281b` after PRs 137/138, retaining both gate rows and release history. Final full gate: 70 suites, 785 passed, 9 failed (all absent private Apex CLI); format, Clippy, deny, sweep, audit passed. The prior gate had 784/10 including a progress line-cap violation, then fixed. Earlier combined v1 bundle `7af98fd` opened and quit with 0 leftovers; rebased bench noisy. No local Developer ID Application identity. Plan: `docs/release/V1_PLAN.md`; fleet evidence: `BBEOD07_READY.md`. PR 139 remains open, so the conditional guard is deferred.
- BB-GAT-024 (`bbeod-gat-024-fixture-eperm`, READY with gate red): saved BB-GAT-022 gate artifact shows seven harness tests hit `read_dir` EPERM after one passed; exact historical path was omitted. This corrects its READY note, which counted only two EPERM failures. A sandbox denial of `_Harness` source root reproduced the panic. Test RED on old helper, GREEN with embedded bytes, RED on mutation, GREEN restored. Rebased onto PR 138; final gate: fmt, Clippy, sweep, audit pass; 27 suites, 533 passed, 9 failed (all missing private Apex CLI); the two reported dotnet tests passed, no EPERM. No full green gate verdict. BB-GAT-022 (`bbeod-gat-022-list-stall`, READY with gate red): bounded child and pipe waits; its gate had 611 passed and 11 failed (7 fixture EPERM, 4 missing Apex).
- BBEOD44 (`bbeod-44-tests-filter`): RED on `origin/master` layout: 1857 px of filter text in a 300 px right-docked panel. GREEN window test 1/1; removing horizontal scroll is RED because the caret leaves its viewport. Audit clean; gate green (3 suites, 368 passed, 0 failed). Live worktree readback remains unverified: desktop controller returned `cgWindowNotFound`. Reported inability to click itself remains unproven.
- BBEOD46 (`bbeod-46-find-count`, READY): in-file and project Find show current/total and Previous/Next. Both window tests RED first, then green; 2/2 navigation mutants killed. First gate 381/1 exposed a flat-folder source guard (BB-GAT-023); caret-motion test also RED then green. Final gate green: 6 suites, 382 passed, 0 failed. Worktree readback moved Find selection; installed-app visual check follows merge.
- BBEOD45 (`bbeod-45-find-panel`, PR 133 CI RCA): quit test never reached quit in CI 45985075288: setup saw Rust and Python but no Roslyn, then waited 240 s (BB-GAT-021; reason Roslyn was absent remains open). Prior PR 133 CI 45983707640 passed 776/776; locally quit passed 1/1 in 5.96 s and orphan suite 9/9 in 46.06 s. Full gate: fmt and Clippy passed, then a .NET list test stalled; stopped, no full verdict (BB-GAT-022). CI rerun requires repository admin. BBEOD44 and 46 remain pending.
- BBEOD43 (`bbeod-43-no-compiler-server`, 2026-11-21 23:18-2026-11-22 00:05, READY: RED 2 compiles served by a shared server, GREEN by design; 6/6 mutants killed; gate 783/0): every `dotnet` from `bb_dotnet::no_servers` (own group, no compiler server or node; guard test) (BB-PRC-010); TRIAGE shelved by layer/cabinet (PRC-009, GAT-019/020 rows).
- BBEOD42 (`bbeod-42-no-orphan-servers`, 2026-11-20 21:05 (est.)-22:37, READY: 5/8 red at 5ad7d19, 9/9 green, 14/15 mutants killed): no child outlives backback (BB-PRC-009, BB-BUG-094): a `/bin/sh` guard on a pipe ends every owned group however backback ends; launch sweeps dead owners' `children/` records; debugger build grouped; worker and live window tests drain their servers (BB-PRC-007 LEAK). CI fix-forward (run 44768652825): self-ending scripts hold at `wait:go` until the test saw its processes (BB-GAT-020).
- BBEOD41 (`bbeod-41-python-opt-in`, 2026-11-20 14:34-15:11, READY: gate 440/0, 13/13 mutants killed): Python opt-in ruling; default ticks drop Python (Python-only folder keeps it), choice saved only when picked (store v2 `picked` mark, v1 = no choice), Python ignored window-wide when unticked.
- BBEOD39 (`test/late-langs-real`): late languages on real servers, mid-parse recolour; BB-LSP-013 (restart reopened every tab); CI red fixed: walk hold until released, servers end before a test returns (BB-GAT-018).
- BBEOD38 (`perf/first-frame-no-wait`): the window no longer waits for the language walk; languages, menus, servers, colours follow it (BB-PRF-009 FIXED; BB-PRF-008 ACCEPTED).
- BBEOD37 (`chore/gat-shelves-and-size`): GAT in drawers, BB-GAT-017; size by crate (BB-PRF-008), dna-ax first open (BB-PRF-009).
- BBEOD34 (`ci/real-tools`): CI runs real rust-analyzer, pyright, pytest (BB-GAT-016). BBEOD29 (`fix/real-tools`, 2026-11-19): real tools proven; BB-BUG-076..079, BB-LSP-012.
- BBEOD27/28 (#116/#117): rust-analyzer, `bb-cargo` (BB-GAT-010..012); pyright, `bb-python`.
- BBEOD26 (#115, `feat/lang-picker`): C#/Rust/Python ticks; active = ticked and present gates every tool, colour and Debug. ADR-11. BBEOD25: #114.
- FIND-SCOPE (2026-11-07, `find-in-files-scope`): Find in Files gets
  Wu / VS Code / Rider fields. Tab moves text -> in -> files. "in" picks
  the workspace, the file's C# project or folder, or any project (typed
  text narrows); "files" takes globs (`*.cs, !*.md`, `!Tests`), with
  .gitignore still applied. Explorer right-click: Find in Folder....

- CI-WORKERS (2026-11-06, `ci-nextest-workers`): CI runs `cargo nextest`
  workers sized to the runner's RAM; deny and nextest prebuilt and pinned.
- CLOSE-FOLDER (2026-11-06, `close-folder-recent10`): File > Close Folder
  (Cmd+K F) closes the workspace (unsaved tabs ask first) and shows the
  start page. The recent list keeps 10 and drops deleted folders (test
  temp folders took 5 of 8 places). Window tests for both close paths.

- CODE-MAP (2026-11-05, `code-map`): `bb map` (crate `bb-kmap`) for agents:
  crate index, file outline with line numbers, `--find`. Read from source
  each call (never stale). BB-TG-020. README, architecture, conventions and
  roadmap brought up to date (16 crates, gate.sh, shipped features).

- BBEOD08-REAP (`backback_2`): `bbeod-08-reap` from `1391b5c`.
  Shared group ownership covers testkit, Roslyn, and DAP. Red-first tests passed. Gate: 304 passed in 49 suites,
  0 failed or ignored; format, Clippy, deny, and audit passed. Desktop SIGTERM
  reaped two Roslyn processes; GUI test and debug remain unverified
  (`readback/bb_FOUNDATION/BBEOD08/REAP.md`); bench was noisy
  (load1 7.08), with no regression verdict
  (`bench/bb_GENERAL/TEST_DISCOVERY/BBEOD08_REAP.md`). No push.

- BBEOD06-REMOVE (`backback_1`, 2026-11-01): headmate ruling, no MCP.
  Removed `bb-mcp` crate, `bb mcp` commands, desktop Harness panel,
  `_Harness/McpServer` fixture, `Capability::Mcp`. `bb_group` lives on
  in BBEOD08-REAP `bb-process`. AGENTS.md gains the Scope law.

- BBEOD07-MERGE (`backback_2`): merged `origin/master` `6b5e68b` on
  `bbeod-07-release`. Final gate: 301 passed in 46 suites, 0 failed,
  0 ignored; format, all-feature Clippy, deny, audit, path guard passed.
  Bundle opened a visible window and quit with 0 leftover processes.
  Icon corrections and conflict table: `readback/V1/BBEOD07/MERGE.md`.

- BBEOD06-MERGE (`backback_2`): merged MCP panel branch `bbeod-06-gui`
  with master debugger work. Stock full gate: 301 passed, 0 failed,
  0 ignored in 46 suites. MCP panel and Test Explorer GPUI tests passed;
  stock debug fixture stopped at line 14. `readback/V1/BBEOD06/MERGE.md`.
- BBEOD06-FIX2 (`backback_1`, 2026-11-01): B1 orphan group on
  signal/drop/quit, B2 Stop cancels a hung Start. Lessons:
  `readback/V1/BBEOD06/FIX/bb_FIX.md`.
- BBEOD06-FIX (`backback_1`): B3-B8 + F1 fixed test-first on `9d7ea08`.
- BBEOD06-B (`backback_2`): MCP harness panel + engine. Bench:
  `bench/BBEOD06/BBEOD06_GUI.md`, `bench/BBEOD06/bb_BBEOD06_MCP.md`.

## BBEOD05 merge

- Branch `bbeod-05-ship` merged master debugger and Set Next work with
  Test Explorer, code intelligence, and test CLI.
- Stock and patched gates: 267 passed, 0 failed, 0 ignored each;
  41 suites each. Format, all-feature Clippy, deny, audit, path guard passed.
- Served readbacks: patched Set Next, stock `bb debug`, Test Explorer GPUI.
  Evidence and conflict table: `readback/V1/BBEOD05/MERGE.md`.
- Source research found no `runInTerminal` reverse request. No push.

## BBEOD03-LOADCOUNT (backback_1)

- Same branch. Families: load state from summed batch lines; fixed test
  walls around Roslyn readiness. `LoadState` counts distinct paths; tests
  wait on the readiness line, then a request budget; failed projects reach
  `bb open`, `bb probe` and the status bar.
- Gate: 41 suites, 289 passed, 0 failed. Loops 20/20. MbTx 17/17, 0 written.
  Record: `readback/V1/BBEOD03/BBEOD03_FIX/BBEOD03_LOADCOUNT.md`.

## BBEOD03-DIAGVER (backback_1)

- Branch `bbeod-03-diagver` from `3d83ae0`. Family: diagnostics not tied
  to the document version. Versioned store, pull returns its own answer,
  poison is an error, `Event::Diagnostics` carries `DocVersion`, the window
  shows a list only for the version it shows.
- Readback found a first-fix bug: Roslyn "unchanged" after an edit put the
  old list one edit behind. Fix: always pull the full list.
- Gate: 41 suites, 279 passed, 0 failed. Worker loop 20/20 at 2 threads.
- Open: Roslyn reload lines double-count a project (`_Core` twice, sum 5
  of 4). Next unit after BBEOD07-VERIFY2.
- Record: `readback/V1/BBEOD03/BBEOD03_FIX/BBEOD03_DIAGVER.md`.

## Earlier units

BBEOD05 (debugger, Set Next, exit code), BBEOD05-FIX and BBEOD07-FIX: see `HISTORY.md`, the goals board `bb_roadmap/GOALS.md`, the readbacks under `readback/V1/` and `git log`. Bugs and failures: `hubs/failures/TRIAGE.md`.
