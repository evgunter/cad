---
id: a-cell-just-outside-a-seam-is-read-as-meeting-the-face-by-its-section-splines-spill
kind: issue
title: A cell just outside a face across its seam counts as meeting it, because the section spline that ends on the seam widens the face's extent by more than the chart's slack
status: open
opened: 2026-12-23
---


## Finding

From the torus-line lane (2026-12-23, f64, ε 1e-9), on the intersection of
the donut and the moved ball
(`germ_sphere_torus_placements::the_spline_edge_placement_under_every_op`),
on main with PRs 9967, 9971 and 10029 and the obtuse-corner change. Three
torus/torus pairs refuse there: `2v3`, `5v5` at vertex 2v1; `3v1`, `4v1` at
edge 3v1; `4v1`, `5v5` at vertex 1v1.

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
