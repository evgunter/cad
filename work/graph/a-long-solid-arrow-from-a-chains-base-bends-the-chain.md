---
id: a-long-solid-arrow-from-a-chains-base-bends-the-chain
kind: issue
title: graph layout: a long solid arrow from a chain's base pulls the chain's links aside
status: open
opened: 2026-12-05
priority: P3
cost: M
refs: [8405, graph-layered-layout]
---


Found by the delta review of PR 8405. In `crate::graph_layout`, solid
nodes are placed among themselves by hold weight, and a solid lane's
hold (`HOLD_LANE = 2 * HOLD_READ`) outweighs a one-read chain link. So
a chain `0→1→2→3→4` plus `solid(0, 4)` draws with centres ×2
`[120,216,216,216]`, and the chain's first arrow slants. A boolean that
reads a base body and the last fillet of a chain built on it has this
shape. The module doc states the behaviour honestly.

The question is which should win: the chain's straightness or the
long arrow's. One answer is to rank chain links above lanes within the
solid stage. The reviewer's red test:

```rust
#[test]
fn a_solid_lane_from_the_base_bends_or_not_the_chain() {
    let sizes = vec![BOX; 5];
    let arrows = vec![solid(0, 1), solid(1, 2), solid(2, 3), solid(3, 4), solid(0, 4)];
    let out = layout(&sizes, &arrows, Spacing::default());
    check_invariants(&sizes, &arrows, &out);
    let c: Vec<i64> = (0..4).map(|v| out.boxes[v].min.x + out.boxes[v].max.x).collect();
    assert!(c.iter().all(|&x| x == c[0]), "chain bent by a solid lane: {c:?}");
}
```

Look at real corpus documents in the pane before deciding.
