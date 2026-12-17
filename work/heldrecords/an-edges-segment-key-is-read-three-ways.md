---
id: an-edges-segment-key-is-read-three-ways
kind: issue
title: An edge's segment key (its two ends' sorted point keys) is read three ways: census::edge_segment_key, classify's insert_crossings, lineage's own sort
status: open
opened: 2026-12-06
priority: P2
cost: M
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
