---
id: three-crossings-in-band-along-one-seam-refuse-by-sweep-order
kind: issue
title: At a shallow angle a partner seam under the zero off a node refuses by a different arm in each operand order
status: open
opened: 2026-11-30
priority: P3
---


Found by TANG U2b's second fix pass (PR 7886).

**What.** Two unit rods, axes meeting at `θ = 0.05`, A as extruded (its
seam through the node) and B spun about its axis by `k·zero`,
`k = 0.3, 0.5, 0.8`. B's seam is under the zero off the node across A's
seam, and its two bisector-plane crossings are `2δ/sin θ = 40·k·zero`
apart: definitely apart, so B's seam does not pass through the node
(`crates/topo/src/boolean/factored_crossing.rs`, `plane_reads`), and
each crossing lands on A's seam, in band of the node between them.
Three vertices are asked of one seam within the band.

Both orders refuse, by different arms, at ε 1e-9 (at 1e-6 `k = 1`, the
zero's edge, joins them):

| k | A, B | B, A |
|---|---|---|
| 0.3 | `CurvedPierceUnsupported` | `CurvedBooleanUnsupported` |
| 0.5, 0.8 | `CurvedPierceUnsupported` | `Escalated(Containment)` |

The sweep reads A's edges first in one order and B's in the other, and
the first reading to meet the crowding refuses.

At ε 1.37e-12 the same row is red at one more angle, `θ = 0.2`, `k = 1`: the
union refuses `CurvedPierceUnsupported` in one order and `Containment` in the
other (main `e6fb68a695c`, 2026-12-24; found by EMBEDGATE).
At 1e-12 it passed.

**Pinned** as the listed exception of
`bisector_nodes::a_seam_near_a_node_answers_alike_in_either_operand_order`
(`crates/sweep/tests/bisector_nodes.rs`), which asserts the kinds agree
at every other cell.

**Done when** the crowding is one decision read before either
operand's edges are split, so both orders refuse by it, and the row's
exception is removed.
