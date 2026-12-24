---
id: an-edges-segment-key-is-read-three-ways
kind: issue
title: An edge's segment key (its two ends' sorted point keys) is sorted by hand in classify and lineage beside census::segment_key
status: open
opened: 2026-12-06
priority: P4
cost: E
---


Filed by HELDRECORDS' `stack-land` lane on PR 7481's review (S5),
2026-12-06.

An edge's segment key (its two ends' point keys, the lesser first) has
one home, `census::segment_key` / `census::edge_segment_key`
(`crates/topo/src/census.rs`). Two other readers spell it themselves:
- `splitting::classify::insert_crossings` sorts `[key(u), key(v)]` for
  the crossing shared by two line edges on one segment;
- `lineage.rs` sorts an edge's two end points for its cell key.

Each must agree with the census's order for the split's
`shared_segments` and its `on_lines` (`splitting/mod.rs`) to meet. Route
both through `census::segment_key`.

Re-banded P2 → P4 (2026-12-24, tracker clean-up): the three spellings agree today, so this is one helper to share. `edge_segment_key` is gone; the home is `census::segment_key`, and the two hand sorts are in `splitting/classify.rs` and `lineage.rs` (`Shape::of`).
