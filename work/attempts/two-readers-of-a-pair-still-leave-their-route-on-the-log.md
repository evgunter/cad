---
id: two-readers-of-a-pair-still-leave-their-route-on-the-log
kind: issue
title: Two readers of a pair of spans still leave their route on the log: a pair's pose asked alone, and whether two stand apart past their shared ends
status: open
opened: 2026-12-29
priority: P2
cost: S
---

`curve_pair::meet` and `InOnePlane::meet` record their answer and none of their
readings (`curve_pair::said`). Two readers beside them read a pair of spans and do
not:

- **`curve_pair::pose()`**, which topo asks alone whether two segments are of one
  line (`crates/topo/src/census/curved.rs` `segments_share_a_run`, under a scope of
  its own).
- **`apart_past_ends`** (`crates/geom-brep/src/curve_pair/beside.rs`), whether two
  spans stand apart past the ends they share. topo's door reads it off the log
  with the meeting (ledger row F54). Any other caller has its pieces' verdicts
  on it.

Neither is known to part a box from its members.

Done when each records its answer alone, held to its members as
`curve_pair/answer_rows.rs` holds `meet`.
