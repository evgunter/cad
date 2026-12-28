---
id: a-face-that-falls-apart-where-its-loop-touches-itself-passes-the-gate
kind: issue
title: A planar face that falls apart where its one loop touches itself passes the gate with the touch's record
status: open
opened: 2026-12-28
priority: P1
cost: M
---

A face is one region (`crates/topo/README.md`). Two loops of a face that meet are refused, and a boolean joins them or
divides the face there (`crates/topo/src/boolean/loop_touch.rs`). One loop that touches itself is handed to the gate,
which asks only that a record names the touch. Where the loop falls apart there into two that each bound a region, the
face is two, and it passes as one. So the same region is one face or two by how it was built, and a reader that takes a
face as one region (a region door, a mesh, a name) is told so of two.

**The least body**: a bar with one prong that touches another bar, the two joined by an arm, on a plate. It comes back
valid with 18 faces, its floor one face of two regions.

**Dividing there as well was built and measured** (PR 11960, before it was narrowed to faces with two loops that touch).
The operand of `crates/sweep/tests/a_boolean_where_a_face_touches_itself.rs` is then built with two faces, and its rows'
66 operations come out so, each volume that builds the right one:

| | |
|---|---|
| gained, 11 | 6 that refuse `RunBetweenVertices`: the point has one vertex then, with a corner of each face, so nothing runs between two; and 5 that refuse `ResultInvalid` |
| lost, 13 | the wedge through the corner, `a ∪ b`, `b ∪ a` (`ClassificationInvariant`, "two edges touching along a line are read at other than their two ends") and `a ∩ b` (`Euler(NotSameFace)` in the join); all six of the corner beside a horn, and four along a horn's ray (`Escalated`, `SectorRead::Straight`) |

**Two readers have to know such a vertex first:**

1. the edge–edge rows of the reduction (`boolean/mod.rs`, `touch_rows`) and the join's rings, at a vertex where one solid
   has two faces of one plane;
2. the corners, at one of no angle between two edges that bend apart
   (`work/selftouch/an-operands-cusp-corner-on-a-face-of-the-others-refuses-as-a-spike.md`).

**Done when** both are cured, the division is asked of every planar face, the 11 are gained and none of the 66 is lost;
and tier 3, or the gate, refuses a loop that falls apart so and was not divided, by a body built by hand.
