# BB-GAT-022 — Wait for the leader, then close its group

id: BB-GAT-022
family: GAT
status: OBSERVED
date: 2026-11-28
source: `bb_crates/edge/dotnet/bb_sdk/src/sdk/bb_no_servers.rs:54-137`

A direct child can exit while a descendant still owns its stdout or stderr.
Waiting for output EOF first can block forever while the direct child is
defunct. Drain pipes while the leader runs, give the leader its own deadline,
end the owned group after it exits, then collect the remaining pipe bytes
under a separate deadline. A watchdog test must demonstrate the old stall
without leaving a long-running child after the test exits.
