---
id: the-offset-lane-asks-the-section-value-over-the-old-edges-ball
kind: issue
title: The offset lane asks the section value over the old edge's ball, which a large move leaves the moved section outside
status: closed
opened: 2026-12-06
priority: P1
refs: [the-section-value-decides-coaxial-cone-cylinder, the-offset-lane-reads-plane-cylinder-on-a-second-lever]
closed: 2026-12-07
pr: 8677
---


Filed from PR 8639's review (the coaxial cone × cylinder unit), on the SHELL orchestrator's ruling: the offset lane is at fault, and the value should keep to its region as its sibling closed forms do.

## Evidence

`topo` `offset_derive::closed_candidates` asks `geom_brep::pair_section` over `region.ball()`, where `region` is the **old** edge's reach. For a pair with no bounded side (cone × cylinder, cone × cone, plane × cylinder), the value cuts and drops components by that region. A move puts the new edge elsewhere: offsetting a cone by `d` moves its apex along the axis by `d / sin α`.

**Measured on PR 8639's first cut**, which listed a coaxial circle only where its ball was not outside the region (the sibling rule):
- `sweep` `offd_r1_probes::a_large_d_away_from_the_apex_is_not_an_apex_crossing` went red. `d = 5` puts the region at the origin with radius ≈0.57 and its reach from the new apex at 7.1. The new circles stand at `y ≈ −6.25` and `−6.85` (radius 0.4), each `Outside`. The lane read no branch, `NoBranch`.
- `sweep` `shell6_r2_probes::r2p5_the_rebaselined_row_asks_the_question_the_old_one_meant` went red the same way at `d = +1.5`.

PR 8639 therefore admits the coaxial circles by the closed form's own station reach (`coc_station_reach` against the region's far side from the apex), not by the region. The review's probe on the unit cone × an `r = 1` wall about `z`:

| region ball | base (the sweep) | PR 8639 | sibling rule |
|---|---|---|---|
| `(0,0,1)`, r ½, holding no circle | empty | 2 closed loops | empty |
| `(1,0,1)`, r 0.3, straddling the upper circle | `Open { cut }` | 2 uncut loops | the upper circle cut, the lower dropped |

`geom-brep` `cone_pair_section::a_coaxial_walls_circles_are_admitted_by_their_station_not_the_region` pins PR 8639's rule; this item re-pins it.

The same lane bypasses the value for plane × cylinder (`the-offset-lane-reads-plane-cylinder-on-a-second-lever`), and that bypass would meet the same wall if it read the value.

Two adjacent observations from the review, which bear on the region the lane hands:
- `ConeRuledPose`'s wall arm reads its coaxial rows at `region.lever_from(apex)` and its generator and apex rows at `region.twice_lever_from(apex)`: two levers in adjacent readings of one pose.
- The cone's convention rows are asked twice, by the value (`kc_cone_aperture_*`) and by the closed form (`coc_aperture_*`).

## Done when

- The offset lane hands the value a region that holds the moved edge, not the old edge's ball.
- The coaxial cone × cylinder circles take the sibling rule: a circle outside the region is dropped, and one that straddles it is cut.
- The two sweep rows above stay green.
- The pinning row is re-pinned to the sibling rule.

## Closed (2026-12-07, PR 8677)

`replace_face::derive_edge` hands the section value the old edge's ball, inflated by `2·(|r_a|+|r_b|)/sinθ` read at the old edge's middle (`moved_region`). This radius is a hit-rate heuristic, not a bound: soundness is carried by containment. `read_over_its_span` (`pair_over_its_span → inside_its_reading`), asked once `end_derived` has put the ends at their corners and those are in order, holds the new edge's own span cover inside the region its section was read over; otherwise it refuses with a typed `ReplaceFaceError::MovedEdgeOffRegion { cause: OffItsReading }`, or escalates in band. A tangent dihedral (`offset_moved_edge_dihedral`) refuses with `cause: TangentDihedral`. Only pairs whose arm reads the region are in scope (`geom_brep::pair_section::reads_region`, a census documented against its `region_of` sites).

The coaxial cone×cylinder circles take the sibling rule: an `Outside` circle is dropped, whole circles are kept. The two sweep rows stay green.

The per-pair argument that a dropped component never lets a wrong one win is written in PR 8677's body. The review checked it geometrically, including the bisector ellipses with both cylinders moved.

The certified least dihedral sine over the edge, and the cylinder residual's under-read of the move, are P2 `a-moved-edges-region-reads-the-dihedral-at-one-point` (hit rate, not soundness).
