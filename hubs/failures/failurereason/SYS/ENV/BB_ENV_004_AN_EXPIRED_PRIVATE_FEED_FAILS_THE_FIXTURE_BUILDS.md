# BB-ENV-004 — An expired private feed fails the fixture builds

id: BB-ENV-004
family: ENV
status: OBSERVED
date: 2026-12-29
signature: `error NU1301: Unable to load the service index for source` with `401 (Unauthorized)`
source: `bb_crates/shell/desktop/src/bb_explorer/panels/tests_panel/view/window_tests/mod.rs` (`fixture`)
observed: `test_panel_lists_runs_a_class_and_opens_a_failure` red after 80 s of retries; green with public sources only
links: fix=no lesson=no evidence=no toolgap=none

## What it is

A fixture's `dotnet build` restores from every feed in the user's NuGet
settings. A private feed whose sign-in has expired answers 401, and NuGet
then fails the restore, though every package the fixture names is public.
CI has no private feed, so it stays green.

## How to confirm

Run the red test again with `RestoreSources=https://api.nuget.org/v3/index.json`
in its environment: green means the feed, not the code. Renew the feed's
sign-in to end it.
