---
id: a-seam-near-a-node-on-a-rim-refuses-by-sweep-order
kind: issue
title: A seam in band of a node that the partner's rim passes through refuses by a different decision in each operand order
status: open
opened: 2026-11-30
priority: P3
---


Found by TANG U2c (branch `tang/pinch-u2c-rims`). The sweep is what
differs, and it does so on main before U2c as well (measured at
`23192da3f`: the same cells, the same kinds).

**What.** Two unit rods at right angles. A is capped at the axes'
meeting point, so its rim passes through both nodes; B runs through,
spun about its own axis so that its seam stands `k·zero` off a node.
B's seam is then in band of two things at once: of passing through the
node (its two bisector-plane crossings stand `2k·zero` apart,
`crates/topo/src/boolean/factored_crossing.rs`, `plane_reads`), and of
lying in A's cap plane, which holds the node and the seam's direction
there. Each is a true reading in band, and the sweep raises whichever
its order reaches first, at ε 1e-9:

| k | A ∪ B, A ∩ B, A ∖ B | B ∪ A, B ∩ A, B ∖ A |
|---|---|---|
| 1, 1.5, 4 | `Escalated(VertexOnVertex)` | `Escalated(Coincidence(VertexOnFace))` |
| 7, 10 | `Escalated(Containment)` | `Escalated(Coincidence(VertexOnFace))` |

Within the zero (`k = 0.3`) the seam passes through the node and every
cell builds; at `k = 0.8` every cell escalates `VertexOnVertex`.

No cell builds a wrong body and none faults: each order refuses, with a
recourse that is true of the pose (move the seam off the node, or off
the cap's plane). What differs is which of the two the user is told.

**Pinned** as the pose listed apart in
`bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`
(`crates/sweep/tests/bisector_nodes.rs`, "the partner's seam"), which
asserts the kinds agree at every other pose and that this one refuses
in every order.

**Done when** the sweep's escalations at one vertex are gathered before
one is raised, so that both orders name the same decision, and the
row's listed pose joins the others. The same shape as
`three-crossings-in-band-along-one-seam-refuse-by-sweep-order`.

## Past the band, and a second instance (U2c fix pass, 2026-11-30)

**Past the band the same pose builds in some cells and refuses in
others.** A capped at the meeting point, B's seam `d` off the node, at
right angles, ε 1e-9, `d` from `1e-6` to `1e-4`: `A ∪ B`, `B ∪ A`,
`B ∩ A` and `B ∖ A` build at their closed forms; `A ∩ B` and `A ∖ B`
refuse `NodeUnbuilt(OnBoundary)`. In those two the arc from the seam's
crossing to the node is re-described by the two walls when an end of it
moves, and does not certify (`boolean::rim_arc_refusal`); the other four
never re-describe it. From `2e-4` every cell builds, and at 75° every
cell refuses alike through `1e-4`. Before the fix pass the two refusing
cells ended in the certification's fault. Main refuses every cell,
since it refuses the rim.

**A second instance, from review 1 of PR 7906** (its n2, not
re-measured here): at 75° with `r = 2`, A's cap `k` zeros below the
station and B's rim vertex `k` zeros off the node, `k = 0.9 … 10`, one
order escalates `Containment(Loop(Boundary))` and the other
`Crossing(OnEdge)`; the same at 90°, `k = 7`, with B capped. Inherited
there too.

