# EMBEDCHART — a vertex-alone corner of two curves (implementer brief)

Unit row:
`work/embedchart/departure-reads-no-curved-corner-off-its-shared-edge.md`
(P0; retitled 2026-12-03, read its last section "Re-measured on main
after 8044, 8049, 8050, 8052 and 8053, and split again" first, then
the earlier sections it cites).

- **Branch**: `embedchart/vertex-curves`.
- **Review tier: dual.** A new reading of a face's corner at a vertex
  shared alone.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.
Its harness pointer is stale: take the census door, departure trace
and per-site stamps from `origin/embedchart/remeasure-main-D`
(`8df5531b6`, on main `5e8870016`; `measure/remeasure-main-D.md` and
`measure/remeasure-main-D/` hold this row's per-ask detail).

## The site

`vertex_corner` reads a quadrant only where one edge is a line: a
corner with both edges curves reads no quadrant, and a straight angle
that `one_conic` cannot confirm has no separator. Witnesses (all
measured SAME on main):
- `a_rim_across…`: the plane's corner of a circle and a line at 90°
  (6 of 11 refusals; two both-stuck at depth 4, four at the floor) —
  check whether "a circle and a line" reaches `vertex_corner` as two
  curves, and say why in the trace;
- the three `crossing_rods` tests: the plane's line-and-circle corner
  at 78°, and the cylinder's two ellipse arcs at a straight angle with
  `one_conic` false, against a plane presented as a point (18);
- the tee at `Interval` (1, at the floor);
- the plane side of the two cone-apex tests (27 both-stuck at depth
  0; the cone side is
  `a-torus-or-cone-corner-at-a-vertex-alone-reads-no-quadrant`, not
  yours).

The row names the fix direction: `vertex_corner`'s quadrant with both
edges curves, and a straight angle `one_conic` cannot confirm read by
conic-vertex's graph separator without `one_conic`. PR 8052 built
`present_curves_corner` / `curves_corner` for a two-curve corner on the
shared cell and gave them one home with `present_vertex_corner`; start
from that home rather than a third spelling.

## Fence and couplings

- Not `one_conic`'s statement problem (EMBEDCONE, parked) and not the
  past-curve × point asks (`a-vertex-alone-pair-both-read-on-through-the-vertex-refuses`,
  P3).
- **Live siblings on `injective.rs`:** PR 8073 (`embedchart/fold-back`),
  PR 8108 (`embedchart/sphere-split-cost`), PR 8097
  (`embedcorner/tied-vertex`: a vertex where two faces leave along one
  ray is a tied vertex and is theirs — a tangent two-curve corner at a
  vertex alone refuses typed `SecondOrder`, not read here), PR 8075,
  PR 8062. Your sibling on this track is `embedchart/both-shared`
  (`corner_of`'s both-shared case). Merge main as these land.

## Done

The common brief's "What must hold" and "Report", plus the census
before and after on every witness above.
