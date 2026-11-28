# BB-UIX-027 — A filter query outgrew its panel

id: BB-UIX-027
family: UIX
status: OBSERVED
date: 2026-11-26
signature: Tests Filter query text extends beyond a right-docked panel; caret offscreen
source: `bb_crates/shell/desktop/src/bb_explorer/panels/tests_panel/view/mod.rs` filter row
observed: window test measured 1857 px of query text inside a 300 px panel
links: fix=yes lesson=yes evidence=no toolgap=none

## Mechanism

The filter row put the entire query and caret in one unbounded text child.
The panel kept its width while that child painted outside it. Keys could
change the filter with no visible change at the input's end.
