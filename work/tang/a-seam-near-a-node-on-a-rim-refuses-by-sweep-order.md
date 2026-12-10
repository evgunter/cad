---
id: a-seam-near-a-node-on-a-rim-refuses-by-sweep-order
kind: issue
title: A seam in band of a node that the partner's rim passes through refuses by a different decision in each operand order
status: open
opened: 2026-11-30
priority: P2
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
one is raised, so that both orders name the same decision; the finish
moves the short arc's end in every order or in none, so that a pose
past the band builds or refuses whole; and the row's listed poses join
the others. The same shape as
`three-crossings-in-band-along-one-seam-refuse-by-sweep-order`.

## Past the band: buildability follows the operand order (U2c, 2026-11-30)

Re-banded P2 on this: past the band the same pose builds in one order
and refuses in the other. Unit rods at right angles, every ε row, from
`0.3·√escalate`:

| pose | builds | refuses `JoinError::SectionArcTangent` (an edge) |
|---|---|---|
| A capped at the meeting point, B's seam `d` off the node | `A ∪ B`, `B ∪ A`, `B ∩ A`, `B ∖ A` | `A ∩ B`, `A ∖ B` |
| both capped there, A's seam `d` off the node on the side beyond B's cap | `A ∪ B`, `B ∪ A`, `A ∩ B`, `A ∖ B` | `B ∩ A`, `B ∖ A` |

The cells that build are at their closed forms. In the two that refuse,
the finish moves an end of the short arc between the seam's crossing
and the node, and the arc's two walls, tangent at the node, no longer
certify along it (`EulerOpError::RebasedCarrier`, margin `1.25e-11` at
`d = 1e-5` on the second pose by review 2's measurement; raised as the
join's refusal, `chord_join::rebased_arc_tangent`). The other four
never move that end. The first pose builds whole from `2·√escalate`;
the second still splits there. At 40 zeros both refuse the arc at its
mint in all six cells. Main refuses every cell of both, since it
refuses the rim.

Pinned cell by cell in
`bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`
("the partner's seam", "the rim's vertex beyond B's cap").

## In the band: more instances of the first kind

- **A rim's vertex beside two caps** (found by the same row): both rods
  capped at the meeting point, A's seam `k` zeros off the node on B's
  side, `k = 1 … 7`: the two orders escalate different decisions. The
  row asserts every cell escalates.
- **From review 1 of PR 7906** (its n2, not re-measured here): at 75°
  with `r = 2`, A's cap `k` zeros below the station and B's rim vertex
  `k` zeros off the node, `k = 0.9 … 10`, one order escalates
  `Containment(Loop(Boundary))` and the other `Crossing(OnEdge)`; the
  same at 90°, `k = 7`, with B capped.
- **From review 2** (its n-3, not re-measured here): both caps in band
  at 120°, `k = 1`, `Coincidence` in one order and `Crossing` in the
  other.

All inherited from the sweep, which U2c does not change.

## 2026-12-10 — a foot's rim off the node against an oblique cap (TANG U2d, review 1 of PR 8825, N5)

The steep foot of `crates/sweep/tests/rim_star_nodes.rs` (a slab below
`z = 2y` with a unit rod about `z` standing on it) lifted `0.9` zeros
along `z`, against a unit rod about `y` capped obliquely at `z = y/2`:
with the foot first every op escalates `VertexOnVertex` (margin
`1.34e-9`); with the rod first every op builds. The same split by
order, from a rim rather than a seam. Pinned as found in
`rim_star_nodes::the_steep_foot_off_the_node_answers_by_operand_order`.


## The mouth and the foot at `z = y/2` (TANG U2e, 2026-12-10)

With a seam at a node beside a rim built (branch `tang/pinch-u2e-seam`),
the same class shows on the rim cut shallower than the ellipses. The
mouth and the foot cut at `z = y/2`, against a rod about `y` through
whose seam stands `k` zeros off the node: at `k = ±0.9` and `3`, `∪`
and `∩` escalate `VertexOnVertex` with the rim's operand first and
`Coincidence(VertexOnCurvedFace)` with the rod first. Within the zero
(`k = 0`, `0.3`) and from `12` zeros every order answers alike, and no
cell faults. The same cells and kinds on main with the row copied over.
Listed apart in
`rim_star_nodes::a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order`.

## The square mouth and the foot (TANG U2f, 2026-12-10)

With a seam lying along the partner's trace built (branch
`tang/pinch-u2f-trace`, PR 8905), the mouth and the foot with their cap
at `z = 0` join the near-node row. Against a rod about `y` through whose
seam stands `k` zeros off the node, `∪` and `∩`, the mouth and the foot
alike:

| k | rim's operand first | rod first |
|---|---|---|
| 0, ±0.3, 0.6, ±0.9, ±12, 20, 40 | alike in both orders | alike |
| ±1 … ±4 (1, ±1.5, ±2, ±3, 4 measured) | `VertexOnVertex` | `Crossing(OnEdge)` |
| ±5 … ±10 (±5, 6, ±8, 10 measured) | `Containment(Margin)` | `Crossing(OnEdge)` |

No cell faults. Measured on the branch; `k = 3` measured identical on
`origin/main` with the poses copied over, and review 1 of PR 8905 found
`1.5, 2, 5, 8, −3` identical on main too. Listed apart (the sampled
`k = 3`, and the band rule for any offset in `[1, 10]`) in
`rim_star_nodes::a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order`.
