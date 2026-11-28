# BB-GAT-024 — A fixture is a runtime input unless embedded

id: BB-GAT-024
family: GAT
status: OBSERVED
date: 2026-11-29
source: `bb_crates/edge/dotnet/testkit/tests/common/mod.rs:15-22` at `origin/master`
source: `bb_crates/edge/dotnet/testkit/tests/common/bb_embedded.rs`

The gate assumed that a compiled test binary could always walk its source
checkout later. A sandbox denial reproduced EPERM on the source fixture even
though compilation had already succeeded. The shared embedded fixture keeps
test setup independent of runtime access to that checkout. The original
gate omitted the `read_dir` path, so a specific macOS privacy decision must
not be inferred from its panic alone.

A shared source test can be compiled into more than one package. The first
follow-up gate showed that `CARGO_MANIFEST_DIR` pointed at testkit or CLI
depending on the binary. Find the shared fixture from their common ancestor
and exercise the guard through both packages before the full gate.
