---
id: the-support-test-reads-five-fixed-directions-and-misses-the-one-that-parts-a-curved-cell-from-its-partner
kind: issue
title: The support test reads five fixed directions and misses the one that parts a curved cell from its partner at the depth floor
status: closed
opened: 2026-12-10
closed: 2026-12-10
pr: 8945
priority: P1
cost: M
refs: [a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge]
---


## Finding

`support_separation` (`crates/topo/src/clearance.rs:5525`) bounds two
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

## Moved (2026-12-10, PR 8945, `embedwalk/support-search`)

At the depth floor, where a pair that is not decided is refused,
`apart_by_support` now searches for a better direction than the five
wherever they leave the pair undecided (`searched_separation`,
`crates/topo/src/clearance.rs`). It is a bounded pattern search on the
unit sphere over the hulls' supports, starting from the best of the
five: at most `SEARCH_ROUNDS = 12` rounds of up to eight directions,
from a step of `SEARCH_STEP = 0.25` rad. The gap is certified along
the result through the same support reads as before. Above the floor
nothing changes. Searching at every depth read the same verdicts on
both witnesses, but cost `review_curved`'s pair-budget asks about
nine times their time.

Both witnesses no longer refuse `Budget(Depth)` at the gate's budgets,
and neither certifies. Each union now refuses
`Uncertified { shared: Edge(_), arm: Departure }` at the same face pair,
at the cylinder's section by the partner's plane:

| witness (`sweep`) | bodies | main | now |
|---|---|---|---|
| `review_curved`, `r=0.05 c=-0.05 θ=1e-3`, both `lb` | A ∪ B, B ∪ A | `Budget(Depth)` at Cylinder `6v1` / Plane `9v1` (`2v3` / `7v1`) | `Departure` at the shared edge `10v1` (`20v1`) |
| the strut, phase 2, tilt −0.4 / −π/4 / −0.9, plane `±0.6ε` or `±0.9ε` off the vertex | A ∪ B | `Budget(Depth)` at Cylinder `2v1` / Plane `5v3` | `Departure` at the shared edge `7v1` |

Pinned by
`review_arm_vs_reach_probes::review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor`
and
`a_split_through_a_wrap_edges_vertex::the_strut_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor`,
which read `Budget(Depth)` on main (probe run 48710412340). The
departure refusal is EMBED's ground, filed there as
`a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge`.
What is left here is whether a witness of another shape misses the
parting direction by more than twelve rounds from a quarter radian
reach.

## Closed (2026-12-10, PR 8945)

Neither witness shows the finding any more: at the gate's budgets each
pair the five directions missed is parted along a searched one, and no
union refuses `Budget(Depth)`. The two pins read so on PR 8945's head at
the default ε, at 1e-6 and at 1e-12 (probe runs 48726486921, 48726491146
and 48726495075). At 1e-6 `review_curved`'s pose is in band and its
unions do not build, so its pin asks nothing there. The unit row
`clearance::support_rows::a_pair_the_five_directions_miss_is_parted_along_a_searched_one`
reads the search on the reduced pair, and fails when the search is
skipped (run 48710450402) or its bound is inflated by one escalation
(run 48726499435).

What the witnesses refuse now is the departure arm at the shared section
edge. That is EMBED's ground, filed as
`a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge`.
No witness is known whose parting direction lies beyond twelve rounds
from a quarter-radian first step; such a pair would be refused
`Budget(Depth)` as before.
