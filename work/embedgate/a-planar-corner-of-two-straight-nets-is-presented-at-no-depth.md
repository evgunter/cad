---
id: a-planar-corner-of-two-straight-nets-is-presented-at-no-depth
kind: issue
title: A plane face's straight vertex between two spline edges is presented at no depth, so a pair that shares it alone refuses Departure
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## Finding

Two rows of `crates/topo/src/boolean/planar_lane_rows.rs`,
`a_cubic_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds` and
`a_cubic_prism_whose_run_is_not_read_says_why_and_blames_no_operand`, refuse
where a build asks the embedding question. Measured on the gate
(`embedgate/merge-main-3` with `embedgate/edge-on-its-surfaces`), with a
trace of every cell pair:

- `Uncertified`, arm `Departure`, faces 3v1 and 7v5 at `Vertex(7v1)`, at ε
  1e-9 and 1e-12.
- Both faces are planes, and they share that vertex alone. The union splits
  one of the prism's straight cubics there, so face 3v1 has two spline edges
  at it, 1v1 and 10v1, the two halves of one straight line.
- Its part there reads `Structural` at the vertex, in every cell that holds
  it. A straight vertex between two *line* edges is read as their line. The
  same vertex between two nets is not: the plane's corner readers take
  `Curve3::Line` alone for a straight edge, and the corner of two curves asks
  that they lean apart (`curves_lean`), which these do not.
- 7v5's part is presented. No separator is asked, as one side has no part.

Without `edge-on-its-surfaces` the same bodies stop earlier, at faces 1v1 and
3v1 across Edge 7v1, so these rows depend on that branch too.

**What did not help.** `planes_through` finds no plane through a straight
net's collinear control points. A prototype that chose one as a line's is
chosen, read along the curve to the band, moved nothing: this pair shares no
edge, and never asks for it.

**At ε 1e-6** the first pair to stop is 3v1 and 15v1, on its budget, after 94
to 181 s. That is not traced, and may have another cause.

## No file is known to bring such an edge

`step-import` tests every spline curve it reads for being a line or a circle
(`crates/step-import/src/recognize_curve.rs`, `try_line`; called where the
carrier is built, `entities.rs` `nurbs`). One whose locus is its chord within
the file's tolerance becomes a `Curve3::Line`, at any degree and knots, and
with varying weights too. So a straight cubic written by an exporter arrives
as a line. The one straight net its rows show staying a spline has weights
near `1e-300`, where the certificate underflows.

The two tests set the cubic by hand (`set_edge_curve`). **Not checked:**
whether the kernel makes one itself. The first body to try is a plane cutting
a spline wall along one of its straight rulings, whose section is fitted as a
spline (`plane_nurbs_ssi`), then split at a vertex on the plane.

## Why it is a design fork

The fix would read an edge whose net is straight as its line where a plane
face is presented. It is not a tighter reading of what is there:

1. A straight net lies on its line only to rounding. Reading it as the line
   concedes a distance that no clause covers. It would be decided within ε,
   and counted with the shared edge's own error.
2. The net's parameter need not run evenly along the line, so the line cannot
   replace the stored curve: the face's chart images are kept against the
   net's own parameter.

Not built (EMBEDGATE's orchestrator, 2026-12-24). It goes up as a fork if a
body a user can make needs it.

## The kernel makes such edges itself (2026-12-24)

From the rest ask's hunt, on main `f268050575`. A plane that cuts a loft with
straight sides leaves each cut edge as a cubic `Curve3::Nurbs`, straight, on the
plane face too: a level or leaning cut, a box bite, a plate with a lofted boss or
pocket. No body found has this row's vertex, a straight one between two halves of
such an edge. What refuses first is the turn between two of them, square to the
face's chart, which a user reaches with a draft:
`embedcorner/a-corner-of-two-spline-edges-square-to-the-chart-is-read-by-no-run`.
A second cut through one of these edges would make this row's vertex, and was not
tried.
