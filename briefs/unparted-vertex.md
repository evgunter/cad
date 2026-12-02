# EMBEDCHART — two presented faces at a vertex alone, unparted (implementer brief)

Unit row (`work/embedchart/`):
`a-shared-vertex-the-chart-holds-on-one-clip-only-reads-no-zero` (P0;
re-scoped and re-titled 2026-12-02 to this exit). Branch
`embedchart/unparted-vertex`. Review tier: **dual** (two reviewers,
concurrent on one frozen head): a new separation between two faces that
touch at a point is exactly where a reading certifies too much (PR
7320's first `curve_onward` was unsound in a way no suite row caught).

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.

## The exit

Both faces of the pair are presented in the cell (`Of(..)` or
`Pair(..)`), they share a vertex alone, and no separator parts them, so
the walk splits to depth 40 and refuses. Main and stuck-typing's head
alike (`measure/remeasure-main-a.md`, `measure/remeasure-stuck-a.md`).

## Witnesses

- **A circle through the vertex against a plane corner** (the half-rod
  rim, the keel): cylinder `Of(None)` × plane `Pair(Point,Point)` /
  `Of(Point)`.
- **Two circles through one vertex** (`a_cylinder_through_a_hole…` ×2,
  `a_boss_over_two_holes…`): both cylinders `Of(None)` or both
  `Of(Point)`. The first two also give 12 and 24 `Crosses` asks on
  stuck-typing's head, untraced: check whether they are honest before
  you build on those bodies.
- **The fillet group's four at `Interval`**: cylinder `Of(None)` ×
  plane `Pair`, unparted (`measure/remeasure-main-a.md`, row 4, lists
  them).
- **A torus's reflex corner against a plane**:
  `contact11_torus_chart_l::a_notched_half_donut…`, torus `4v1`
  `Of(None)` × plane `7v5` `Of(Curve)` across `18v1` at the L's reflex
  corner `(π/2, 0)`.
- From `departure-reads-no-curved-corner-off-its-shared-edge`
  (`measure/remeasure-main-b.md`): `a_half_rods_rim…` and
  `a_prism_edge…`, both presented and unparted at depth 40.
- The unit pins the row names (`a_wall_and_a_corner_at_a_vertex_mid_line…`,
  `a_side_through_a_vertex_is_zero_only…`) stay true.

## The question to answer by tracing

For each pair: which separators were offered (the graph separator, the
vertex-alone quadrant reading, the plane of a circle, a carrier arm),
why each failed — a sign it could not read, a face it does not cover,
a band it could not clear, no separator of that kind for this pair of
presentations — and whether the two faces are in fact apart near the
vertex (tangent there, or meeting at an angle). Decide by the trace
whether the class is one missing separator, a separator that exists
for a plane or cylinder chart and not for the presentation at hand
(the row `a-torus-or-cone-corner-at-a-vertex-alone-reads-no-quadrant`
is the torus/cone half of the quadrant reading, P2 on this slate: take
it in if the trace puts it under the same fix, and say so), or a
presentation that hides what the separator needs (`Of(None)`: a face
with no zero, where the zero is the vertex). Name which, per witness,
before fixing.

## Siblings

`embedchart/clip-end-cover` (`present_chart_in`'s cover check at a
clip's end) is live on the same file at the same time. If either
changes what the other reads, both say so.
