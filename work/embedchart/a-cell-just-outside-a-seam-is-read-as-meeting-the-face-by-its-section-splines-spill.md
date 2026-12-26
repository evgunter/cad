---
id: a-cell-just-outside-a-seam-is-read-as-meeting-the-face-by-its-section-splines-spill
kind: issue
title: A cell just outside a face across its seam counts as meeting it, because the section spline that ends on the seam widens the face's extent by more than the chart's slack
status: closed
branch: embedgate/a-splines-end-past-its-line
pr: 10207
priority: P1
opened: 2026-12-23
closed: 2026-12-24
---


## Finding

From the torus-line lane (2026-12-23, f64, ε 1e-9), on the intersection of
the donut and the moved ball
(`germ_sphere_torus_placements::the_spline_edge_placement_under_every_op`),
on main with PRs 9967, 9971 and 10029 and the obtuse-corner change. Three
torus/torus pairs refuse there: `2v3`, `5v5` at vertex 2v1; `3v1`, `4v1` at
edge 3v1; `4v1`, `5v5` at vertex 1v1.

Two more bodies of that test refuse on three torus/torus pairs each with
the same splits and certified cells as these (216 and 21, 165 and 31, 170
and 21): one of 7 faces at 16v3, 20v3 and 18v3, and one of 6 faces with
`3v7`, `4v5` at 14v3 and `3v7`, `9v1` at 17v3. Taken as the same case by
those counts; their cells are not traced.

The cell that sticks lies wholly outside its face. For `4v1` it is
`u ∈ (6.28309, 2π)`, and the face lies on the other side of the donut's
seam: its corner at 1v1 is between the parallel `v = −π/2`, from `u = 0`
to 0.292, and the meridian `u = 0`. The face's third edge is the section's
spline, which ends on the meridian. The stored extent starts at
`u = −2.99e-12`, and on `2v3` at `−9.26e-14`, since the spline's enclosure
spills over the seam it ends on.

`sheets` (`crates/topo/src/injective.rs`) reads a cell as meeting a copy of
the extent where they overlap by more than `chart_slack`. The spill is
wider than that slack, so the cell meets one copy instead of none. It is
then not `Vacuous`, and the corner it touches from outside reads `Local` at
every depth, so the pair splits to the floor.

## What a fix needs

The extent ended at the coordinate line its boundary ends on, or the spill
bounded by what the spline's end is off that line, so that the cell reads
`Missed`. Check that no face point is dropped: the spline's own points past
the seam, if it has any, are the ones in question.

**PR 10076 does not cover it.** It reads the reach on the cell's own span
where the clip to the extent leaves no more than the touch, a few ulps
(about 1e-14 here). These clips leave 9.3e-14 and 3.0e-12, which its own
row holds as the face's part of the cell.
Measured with its change on: the three pairs refuse as before, with the
same 216, 165 and 170 splits.

**The spill is the row's own end, not looseness in its box** (logged
2026-12-23). On `4v1` the spline's row ends at `u = −2.98869e-12`, a point,
where the meridian and its vertex are at `u = 0`; its box starts at
`−2.98891e-12`. On `2v3` the end is at `−9.2549e-14`, the box at
`−9.2556e-14`. So the spline's stored end lies past the seam, off its vertex
by that much and well inside the body's tolerance.

`extent_of` (`crates/topo/src/clearance.rs`) meets a moving row's end with
the held line at their corner only where the two enclosures overlap; a
disjoint pair is not met, and the row keeps its own end. These are disjoint.
So letting a spline row be read at its ends, by the sign of its derivative,
does not free the pairs by itself. The row's few points between the seam and
its stored end would also have to be read as the vertex, as the lift reads
the joint (`Lift::joint_point`).

## What the unit does

Such a row is read up to the line in the face's extent (`clearance::past_line`,
`Boundary::chart_extent`): the shortest piece whose removal leaves the rest of
the row, by its box, wholly on the line's near side is left out, where it is
at the vertex. That is, its farthest point from the vertex's stored point, in
metres, is decided zero at the band. Each piece is decided by itself.

The three pairs above are then `Embedded`, and so is the body whole, in 2,450
splits. The pieces left out reach `4.7e-13` and `2.0e-11` m from their
vertices.

**The two other bodies are the same case** (measured 2026-12-24). The
7-face one is `B ∩ O` and the 6-face one `B ∖ O`, of the same donut `O` and
moved ball `B`. Without the unit the first refuses on `1v9`, `11v1` at 16v3
(216 splits), `2v3`, `10v1` at 20v3 (165) and `10v1`, `11v1` at 18v3 (170). The
second refuses on `3v7`, `4v5` at 14v3 (165), `3v7`, `9v1` at 17v3 (170) and a
third pair, `6v3`, `9v1` at 15v3 (216). With it both are `Embedded` whole, in
2,447 and 3,215 splits, and so are the bodies of the test's other three ops.
