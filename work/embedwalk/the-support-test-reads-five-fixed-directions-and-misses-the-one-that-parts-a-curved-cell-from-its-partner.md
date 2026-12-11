---
id: the-support-test-reads-five-fixed-directions-and-misses-the-one-that-parts-a-curved-cell-from-its-partner
kind: issue
title: The support test reads five fixed directions and misses the one that parts a curved cell from its partner at the depth floor
status: open
opened: 2026-12-10
priority: P1
cost: M
---


## Finding

`support_separation` (`crates/topo/src/clearance.rs:5505`) bounds two
cells' separation along the best of five directions: each cell's
normal at its centre, the line between the boxes' centres, and each
carrier's axis. The bound holds along any direction, and the
direction only chooses. On a curved cell at the depth floor, the
direction that parts the pair is often none of the five. Measured on
`curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`'s
`## Traced (2026-12-10, …)` (probe runs 48694107385 and 48695805320,
`embedwalk/curved-witness-trace-probe`, MEASUREMENT ONLY).

| test (`sweep`) | pair | true gap | best of the five at the floor | along the faces' nearest points |
|---|---|---|---|---|
| `review_arm_vs_reach_probes::review_curved` | Cylinder `6v1` / Plane `9v1` (and its mirror `2v3` / `7v1`) | `6.54e-7` | `−2.14e-7` (`nA`) | `+3.42e-7` |
| the same, another ask | the same | `4.75e-6` | `−1.13e-6` (`nA`) | `+4.31e-6` |
| `a_split_through_a_wrap_edges_vertex::a_boolean_through_a_strut_vertex_keeps_one_face_where_the_piece_goes_round` | Cylinder `2v1` / Plane `5v3` | `6.66e-4` | `−9.0e-10` or `+2.7e-11` (`nB`, under the band) | `+6.66e-4` |

On `review_curved` the cylinder's normal at the cell's centre is
`6.4e-3 rad` off its normal at the point nearest the plane's part.
Over the cells' `1.5e-4` that tilt costs more than the gap. On the
strut, the cylinder cell holds the strut vertex, which lies within
`0.9ε` of the plane, so the plane's normal sees no gap. The pair
parts along a direction `10°` off that normal. Each hull is its face
to rounding there (the strut cell's face part reads the same gaps as
its whole carrier), so no finer reading of either cell helps: only
the direction does. Neither cell sags enough to matter
(`review_curved`'s cylinder cell sags `5.9e-8` and `2.4e-7` along its
normal).

## The smallest fix (EMBEDWALK)

Choose `n` from the two hulls' supports rather than from five fixed
directions: for instance a short local search on the unit sphere from
the best of the five, toward a larger `(sb_lo − sa_hi)/|n|`, then the
gap certified along the result as now (`apart_by_support`). That needs
supports only, which every `Hull` arm reads. It decides nothing new:
any `n` gives a true lower bound. The rows to pin are the two tests
above, which refuse `Budget(Depth)` at the gate's budgets today. The
cost is a handful of support reads per distance-path pair, so it is
worth gating to pairs the five leave undecided.
