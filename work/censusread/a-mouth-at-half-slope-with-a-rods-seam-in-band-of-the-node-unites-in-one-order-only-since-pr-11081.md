---
id: a-mouth-at-half-slope-with-a-rods-seam-in-band-of-the-node-unites-in-one-order-only-since-pr-11081
kind: issue
title: Since PR 11081 a mouth at z = y/2 united with a rod whose seam passes 0.3 zeros off the node builds with the mouth first and its result fails its check with the rod first
status: open
opened: 2026-12-31
priority: P2
cost: M
---



## What

CENSUSREAD's PR 11081 (`d0ce4af3fa6`, "A record's meeting is read for its sides at the gate and the census") turned `rim_star_nodes::a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order` red at every ε in the 12-30 nightly. It passes at the merge's first parent `3ac759d1da6` and fails at the merge (GREEN lane B, round 16, bisected locally over the 264 merges between the 12-29 and 12-30 nightlies, and checked at both at the least ε). It reads the same on main `2c3afab539c`.

One pose of the row's grid now answers by operand order:

```text
the two orders answer alike:
a mouth at z = y/2, its seam 0.3 zeros off the node, ∪: [None, Some("ResultInvalid")]
```

The mouth cut at `z = y/2`, united with the rod about `y` turned so that its seam passes 0.3 of the band's zero from the node (in band of it), builds with the mouth first, and with the rod first the union's result fails its own check (`ResultInvalid`). The row asks that the two orders build alike or refuse alike. No kernel fault, and the intersection and the other poses are as before.

The merge reads the sides of a recorded meeting at the gate and the census, and refuses them as undecided where it cannot. Which order is right is not traced: either the rod-first result now holds a recorded meeting whose sides the census refuses, which the mouth-first answer should refuse too, or the census refuses one it should read. The row is pinned at that reading at every ε (`crates/sweep/tests/rim_star_nodes.rs`, `a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order`).

## Done when

The two orders answer alike at this pose (both build at one volume, or both refuse with one kind), and the pin comes out.

```sh
CAD_TOLERANCE_EPS=1.37e-12 cargo test -p sweep --test all -- --exact rim_star_nodes::a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order
```
