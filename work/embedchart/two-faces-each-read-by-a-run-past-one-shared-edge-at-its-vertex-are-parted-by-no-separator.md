---
id: two-faces-each-read-by-a-run-past-one-shared-edge-at-its-vertex-are-parted-by-no-separator
kind: issue
title: An obtuse corner on a coordinate line is read as one run along the line, so a partner that runs straight on past the same vertex is parted by no separator
status: closed
branch: embedgate/obtuse-corner-over-its-lines-axis
opened: 2026-12-22
refs: [two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens]
closed: 2026-12-23
pr: 10091
---

## Finding

From `embed/stuck-junction-trace` (2026-12-22, main `cf43dad81f`, f64,
ε 1e-9, depth 40, 65,536 pairs). **Seen only in a scratch build** that
lets a sphere and a torus read a run through a straight angle
(`STUCKJ_RUN` and `STUCKJ_RUNREAD` of `probes/stuck-junction/` at
`cd9e99a931`). No body is known to reach it on main, where such a sphere
corner is unread and `Structural`.

The sphere `5v7` and the torus face `10v1` of the spline-edge union
(donut ∪ moved ball, `germ_sphere_torus_placements`), asked alone, refuse
`Uncertified { Edge 28v1, Departure }` at the depth floor after 1,293
splits in 330 s. The last cells close on 13v1 and 14v1, the ends of the
shared section edge `28v1`. There both faces are presented, each by a run
on past the vertex along an edge the other does not share:

- the sphere from `28v1` on along `12v3`, a straight angle of the section;
- the torus from `28v1` on along its own seam line, `5v3` or `7v5`.

`past_read` (`crates/topo/src/injective.rs:20966`) reads a side that runs
past the shared cell only against a partner whose zero is on the shared
cell. Here neither is, and every cell holding the vertex reads both faces
so.

## The cause (2026-12-23)

Not a missing separator: a choice between two readings main already has.

At the vertex the partner runs straight on along the section, while the
torus turns onto its own seam at an obtuse corner: 93 to 154 degrees in the
bodies below, the two onward edges 26 to 87 degrees apart and the faces
transversal along the shared edge. The seam is a parallel. `present_curved_as`
tries the column axes `U` then `V` and keeps the first that reads. Over `U`
the parallel advances, so the section and the seam are one run, whose zero is
past the vertex along the seam. Over `V` the parallel has no width, the
section folds back at it, and the zero is the section up to the vertex, the
shared edge alone. The partner's run is then read against an exact zero, by
the graph main has. A pipe with a rod just off its seam ruling has the same
corner and certifies, since a ruling is held on `U`, the axis tried first.

Neither axis can simply be tried first: over the 474 sweep tests in files
that ask `embedded`, 298 cells certify only with the line's axis first and
239 only with `U` first (8 tests reached a 240 s cap and are partly
counted). So the corner is read again over the line's axis only where nothing
parts the first reading (`across_the_line`).

**A second cause at the same corner.** In a cell just across the seam the
columns hold a sliver of the section at the vertex. Its rate box is a
difference quotient of rounding ([-1.2, 14.3] where the rate at the vertex
is 5.872), so the seam's leave was undecided. The rate is now read off a
longer stretch of the same piece too (`Pieces::rate_near`).

**What stays.** A corner whose other edge is held on neither axis has no
such second reading; it is on
`a-corner-of-two-section-splines-at-a-decided-angle-is-read-by-no-run-on-a-periodic-chart`,
which is open. `along_the_next_edge` reads such a corner in columns along its
next edge, whatever the edge's direction. It is asked beside `across_the_line`
and after it, not in its place: each reads corners that the other does not.

## Bodies that reach it (2026-12-23)

With both corner readings in (a torus's coordinate line beside a projected
row, PR 9971, and the one-shared straight run, PR 9967),
on main plus PR 9880's diff (f64, ε 1e-9; `embedgate/torus-line-beside-a-row-ab-probe`):

- **The rod in the tube's shadow**
  (`torus_doors_join::a_rod_inside_the_tubes_shadow_builds_at_its_volume`):
  its four cylinder/torus pairs on torus face `6v3` refuse `Uncertified`,
  `Departure`. Traced on `2v5`, `6v3` at edge `30v1`: of its 233 splits, 102
  hold vertex 13v1 with the cylinder run on along `25v1` and the torus along
  its seam `7v5`, both past the vertex. The other three (`4v3` at `19v3`,
  `5v3` at `29v1`, `9v5` at `15v3`) refuse alike and were not traced.
- **The spline-edge union** of the finding above: `5v7`, `10v1` at `28v1`,
  after 1,293 splits, the count the finding gives. The body stops there first.
- **A plane at 45 degrees to the donut's axis**
  (`germ_plane_torus_frame::a_plane_at_45_degrees_to_the_axis_builds_every_op_to_its_volume`),
  first body, plane `6v5` and torus `8v1` at edge `13v1`: of 1,302 splits, 150
  hold vertex 10v1 with the plane running on along `9v3` and the torus along
  its seam `5v3`, and 141 hold 8v1 likewise (`16v1`, `5v3`).
- **The general pose** (`a_general_pose_builds_to_its_volume`), the first four
  bodies: each refusing torus/plane pair splits to the floor with the plane
  and the torus running on along different edges.

The last two were read with two more changes on, each under a switch on the
probe branch: the graph's piece grown to hold a spline side's own parameters,
and a curved side's heading read off its derivative.

## 2026-12-23: two more bodies, past a decided angle (`embedgate/one-shared-run`)

The one-shared straight angle is read on every chart since that lane. No
body it reaches stops here at a straight angle: the partner is then read up
to the vertex, its zero on the shared cell. Two bodies stop here once a
corner of two section splines at a decided angle is read too (scratch build
alone):

- `sweep::all tang_circle_cylinder::a_tilted_rod_through_a_rim_builds_at_its_sliced_volume`, ∪: cylinders `8v3` and `11v1` at 10v1, past `24v1` along `6v1` and along `23v1`;
- `sweep::all conic_edge_curved_face::a_rim_crossing_builds_in_every_op`: sphere `3v5` and cylinder `4v1` at 10v1, past `15v1` along `17v1` and along `13v1`.

That corner is
`a-corner-of-two-section-splines-at-a-decided-angle-is-read-by-no-run-on-a-periodic-chart`:
neither of its edges is a coordinate line, so `across_the_line` gives it no
second reading.
