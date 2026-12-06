---
id: a-cell-in-the-quadrant-opposite-a-reflex-chart-corner-names-no-zero
kind: issue
title: A curved face's cell in the quadrant opposite a reflex corner of its chart holds the vertex at its rectangle's corner on no clip, names no zero, and is split to the depth floor
status: closed
opened: 2026-12-02
priority: P1
cost: M
branch: embedchart/opposite-quadrant
closed: 2026-12-05
pr: 8336
---


## Finding

Found by EMBEDCHART's lane `embedchart/unparted-vertex` (2026-12-02),
tracing the witnesses of
`a-shared-vertex-the-chart-holds-on-one-clip-only-reads-no-zero` with
each presented piece printed at the unparted split
(`origin/embedchart/unparted-vertex-measure`, `TMP_UV`).

`sweep::all contact11_torus_chart_l::a_notched_half_donut_answers_its_volume`
refuses one ask of three at depth 40: the torus `4v1` against the bar's
side plane `7v5` across the meridian circle `18v1`, the near vertex
`14v1` at `(0, 0, −2.5)`, the L's reflex corner at chart `(π/2, 0)`.

- The torus's cell is `u ∈ (π/2 − 7.7e-4, π/2)`, `v ∈ (−3.1e-3, 0)`:
  the quadrant opposite the reflex corner. The face holds all of it;
  its two edges at the vertex leave along `u = π/2` for `v > 0` and
  along `v = 0` for `u > π/2`, so neither is a clip of the cell, and
  the vertex is the rectangle's corner `(XHi, YHi)` on no clip.
- `zero_of` names no zero there (`Zero::None`), and `sign_on` reads a
  `None` presentation by `ψ`'s value over the whole rectangle. Every
  separator offered vanishes at the vertex, which the rectangle holds,
  so the value never has one strict sign: the meridian's plane
  `x = 0` reads `None` on the torus (and `None` on the plane piece),
  the graph `None` / `Negative`.
- The faces are apart at the vertex: the plane's piece is
  `Of(Curve)` across the shared meridian and signed by the graph; it is
  the torus's presentation that cannot be signed by any separator, at
  any depth (every cell holding the vertex in that quadrant reads the
  same).

The class: a cell's rectangle holds a vertex of the shared cell at a
corner no clip makes, so the zero the separator needs (the corner
point) is hidden. Nothing here is torus-specific; a cylinder's or a
plane chart's reflex corner presents the same.

## What a fix needs

The corner point as the zero (`Zero::Point` at `(XHi, YHi)`), where
the vertex's chart point is the rectangle's corner. It is not, by
construction: the cell's bounds are the walk's dyadic splits of the
face's window, and here `π/2` falls on one because the half donut's
window is `[0, π]`. A presentation that names the corner has to decide
that the vertex is at it (the touch's few ulps, as `vacuous` and
`present_chart` decide a line touching a side), and to argue what a
vertex a rounding inside the rectangle costs the corner reading.
`a-torus-or-cone-corner-at-a-vertex-alone-reads-no-quadrant` is a
different exit (`beside_curve`'s `Structural`) on a different
presentation; this one is presented and unsigned.

## Evidence

- `sweep::all contact11_torus_chart_l::a_notched_half_donut_answers_its_volume`,
  3 asks, 1 refused (dev opt-level 1, 1.1 s), on main.
- **No witness reaches it since `embedchart/unparted-vertex`.** There
  the pair `4v1 × 7v5` is certified at a coarse cell by the one shared
  vertex's path: re-presented against the vertex alone, the torus's
  side through it is its parallel `v = 0` (the edge `10v3`), held by a
  sphere through that circle, against the plane's corner at the vertex.
  The walk no longer splits into the reflex quadrant. Read on past its
  first refusal (`TMP_READON`), the body's refusals are all
  `present_chart_in`'s `sides_are_the_faces` now, and none is this
  cell. The gap stands for a pair the vertex-alone path does not
  certify; a unit row can reach it directly.

## Raised to P1 (EMBEDCHART, 2026-12-05)

The grid-on-line design pair found this the one shape a grid that lands
on stored lines can still produce: a halving that lands exactly on V's
other line puts V at a cell corner. Cutting at every stored line turned
the π/4 coaxial seam from 0/10 to 10/10 refused here. It is load-bearing
for the corner-cut unit's robustness.

## Closed by `embedchart/opposite-quadrant` (PR 8336, 2026-12-05)

`present_chart_in` names the corner: a shared vertex that is a chart
corner (`chart_corners`, `corner_cut`'s reading lifted out), whose two
lines touch the rectangle's sides one-sidedly (`rect_corners`, at
the side or outside it by no more than `few_ulps`), and that no clip
holds, is `zero_of`'s point, where no two clips make one. The
rectangle's two sides move to the lines' outward bounds. Where a line
has width (at `Interval`, or a periodic line moved by turns) the corner
may lie up to an enclosure past the vertex, the vertex inside the
rectangle; the cell's side is at or short of the line's near bound, so
the cell lies on the rectangle's side of the vertex and the rectangle's
points past it are outside the cell (both reviews of PR 8336).

- The chart's notch here is the quadrant diagonal to the cell the
  walk reaches (the edges at `14v1` run along `u = π/2` and `v = 0`
  away from it); main's K brings the walk to it again, and the census
  door's two refused asks of four are certified by the plane through
  the vertex.
- The π/4 coaxial seam with every stored line cut goes 10/10 → 0/10.
- New body row: the notched half donut in five poses at both scalars,
  embedded at `f64` in four; the mirrored pose is filed as
  `a-cell-opposite-a-reflex-corner-whose-line-lies-a-rounding-inside-it-names-no-corner`,
  and `Interval` refuses at the clip-end row's shape.
