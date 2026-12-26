---
id: a-claim-on-a-volume-stays-open-on-an-area-that-no-round-narrows
kind: issue
title: A claim on a volume, and a resolution, can stay open on a face's area that no round narrows
status: closed
closed: 2026-12-26
branch: quad/area-refines
opened: 2026-12-26
priority: P1
cost: H
---

Read from the code by three designers (2026-12-26), and not run.

A volume's questions read the area in two places in `crates/topo/src/props.rs`:

- a resolution is metered as the flux width over three times the least area
  (`mean_boundary_displacement`), so an area enclosure that reaches zero
  leaves the meter infinite however narrow the flux is;
- a claim (`AtMost`, `AtLeast`, `Contains`) is widened by ε times the area's
  upper end (`BoundaryChange::at`), so an area read 10⁵ times too wide leaves
  a claim open that the model determines.

The walk ranks its work by flux width alone (`FaceWork::removable`), and the
patch lanes read a face's area once a call (`AreaRounds::Held`). So the budget
is spent on flux, which cannot help. The trimmed lane has a loop of its own for
this (`climb_area`), with a target that the lane chose.

## Done when

A question refines whatever its answer still waits on: the walk refines a
face's area, cell by cell, when the area is what keeps the question open, on
every lane, and by one mechanism. A steep-weight wall (the (11, 1) wall of
`a-resolution-is-met-by-a-volume-metered-at-the-middle-of-a-wide-area`) under a
claim that its true volume decides is the witness.

What a caller may ask of the area itself is
`a-measured-area-has-no-width-asked-of-it`, and is not this row's.

## Closed (2026-12-26, `quad/area-refines`)

**Run, and real, with a cause that this row did not name.** On a disc segment
lofted straight with a (5, 1) wall of weight factors 1, 200 and 0.01, main
leaves `V ≤ 0.9·V₀` undecided after 56.6 M of its 64 M work, with the volume
known to 1e-10 and the area at 2.9e10 m² for 6.54. The wide area was not the
steep wall's, which reads [3.10, 3.17] at once. It was the flat caps', whose
rims are the wall's rational rows: a flat face's flux about a point of its own
plane is exact, so a walk that ranks by flux never buys it a round.

A question now states what its answer waits on (`topo::props`, `Waits`), flux
or area or both, and the walk ranks the two in one measure. A spline face's
area is refined by blocks (`crates/geom-brep/src/props/quad/area_blocks.rs`),
and a rim lane's by its rounds, which are bought for the area once the flux is
at its floor. `AreaRounds::Held` and `climb_area` are gone. The same claim is
refuted in 0.9 M. Row: `a_claim_beside_a_wide_area_is_decided`
(`crates/topo/tests/a_spline_walls_volume_holds_at_every_degree.rs`). The
(11, 1) wall is decided in 0.83 M; it was not run on main.
