---
id: a-cell-opposite-a-reflex-corner-whose-line-lies-a-rounding-inside-it-names-no-corner
kind: issue
title: A cell opposite a reflex chart corner whose line lies a rounding of the grid inside it names no corner and is split to the depth floor
status: closed
opened: 2026-12-05
priority: P2
cost: M
closed: 2026-12-17
branch: embedchart/p2-triage
pr: 9544
---


## Finding

From `embedchart/opposite-quadrant` (2026-12-05). That unit names a
cell's corner its zero where a shared chart corner's two lines touch
the cell's rectangle and no clip holds the vertex (`rect_corners` in
`crates/topo/src/injective.rs`, read by `zero_of`): the quadrant
opposite a reflex corner. A line touches only at the side or outside
it by no more than `few_ulps` (`within_touch` with `(0, few_ulps)`, as
`on_cell_side` reads a clip's), and the rectangle's sides move out to
the lines' outward bounds.

**Witness:** `sweep::all
a_reflex_corner_on_a_cells_side::the_notched_half_donut_is_embedded_at_f64`,
the pose mirrored across a generic plane, pinned refusing on the torus
`4v1` and the bar's side `7v5` across the meridian `18v1`.

**Traced** (`TMP_TR`, `TMP_OQC` on
`embedchart/opposite-quadrant-measure`, dev opt-level 1). The deepest
torus cell is `u ∈ (−1.571179821991868, −1.5707963267948966)`,
`v ∈ (−0.0030679615757709697, 3.3306690738754696e-16)`. The reflex
corner `14v1` is a chart corner; its meridian line `u = −π/2` is the
cell's `XHi` exactly, but its parallel is stored at `v = 0.0`, which the
mirrored window's grid puts `3.33e-16` inside the cell (the side at
`3.33e-16`). So the line touches no side, no corner is named, the zero
is `None`, and every separator vanishes at the vertex the rectangle
holds. `corner_cut` does not cut there either: the line is within its
touch of the side (`lo + few_ulps < at < hi − few_ulps` fails). The
cell keeps the line a rounding inside it at every depth.

**Measured, not chosen:** reading the line as the side two-sidedly
(inside by up to `few_ulps` too, the env-gated `PROBE_TWO_SIDED` on the
measure branch) moves the mirrored pose's refusal to another pair (the
two tori `4v1` and `8v1`), not to `Embedded`. It would also misread
`ψ` within about the rounding over the sine of the vertex, a reading
the touch's one-sided form was chosen to avoid
(`a-chart-line-a-rounding-of-the-grid-inside-a-cell-at-a-reflex-corner-is-never-its-side`).

**Candidates, not weighed:** the grid's side snapped to the corner's
line where it lies within the touch (the cell's side is then the line,
and the one-sided reading holds), as `embedchart/grid-on-line`'s W does
for a whole-turn window's start.

## 2026-12-11: ONEROUND U13 (`oneround/chart-turns`) left the touch charged

U13 deleted the injective charts' ulp slack where a turn or an extent is
read (`whole_turn`, `continues`, `face_extent`'s lines, nappe and
canonical sheet, the posed extent, `on_sphere`) and kept `sheets`'
periodic overlap's and the
touch's (`few_ulps` at `corner_cut`'s strictly inside, `on_cell_side`,
`vacuous`, `present_chart_in`, the zero-width guard), the reach's and the
cover's (`inward`). With every touch reading exact, `corner_cut` cuts this
row's cell at the line a rounding inside it, but the class this row
belongs to refused on head and was embedded on base: the bar on the
meridian plane, the notched half donut and the vertex on the box face,
each as built at `f64`, `Refused(Uncertified … Departure)`, and the
mirrored notched half donut ran past ten minutes where base (`0b4ea1f793`) refuses in six
seconds. So this row's mechanism is unchanged on main.

Measured beside it (U13's battery, base `0b4ea1f793` and head, ε 1e-9,
`f64`, identical on both): the notched half donut with its bar moved
`1e-15` up (`(0, 3) × (1e-15, 1) × (−3, 3)`) refuses
`Uncertified { 4v1, 7v5, Edge(18v1), Departure }` as built, turned, and
stated 1, 100 and 700 out, and is embedded mirrored; moved `1e-15` down,
as built and turned, it refuses after about ten minutes. The pose that
holds as built is the one where the bar's side is the corner's line
exactly.

## Moved by lane `embedsmooth/iso-mint` (2026-12-10)

`corner_cut` (`crates/topo/src/injective.rs`) now cuts a cell at a
reflex chart corner whose line on the cut axis is strictly inside the
cell and whose other line is inside it or on its side up to
`few_ulps`, so each half holds the corner at a corner. With that and
`zero_of`'s corner beside a spline row, the witness's mirrored pose at
`f64` reads `Embedded`; the row's pin is dropped
(`the_notched_half_donut_is_embedded_at_f64`, all five poses). The
`Interval` poses still refuse on the clip-end row.

The side cut is gated (2026-12-10, the side-cut fork, designer 2's
reading): a corner is cut only where the cut line's enclosure is within
the touch of the cut (`line_on_side` on the face-side half), else the
cell is halved; that restored `the_vertex_on_the_box_face_at_interval`,
which the ungated side cut refused, and kept this row's pose `Embedded`.

## Closed by `embedchart/p2-triage` (2026-12-17)

Re-measured on main `bf4bee2c0d` through the census door of `embedchart/run-junction-measure-final` `a9195069a8` (clearance.rs and validate.rs only), dev opt-level 1, on `embedchart/p2-triage-measure`.
`sweep::all a_reflex_corner_on_a_cells_side::the_notched_half_donut_is_embedded_at_f64`
passes. At `f64` all 6 asks are `Embedded`, the mirrored pose among them,
so the witness's refusal on `4v1` × `7v5` across `18v1` is gone. At
`Interval`, 2 asks are `Embedded` and 4 are refused
`Uncertified { 4v1, 7v5, Edge(18v1), Departure }`. Those 4 are the
test's own `Interval` pins, and its docs put them on EMBEDSMOOTH's
reach-and-touch row, not this one. The section above dated 2026-12-10
records `embedsmooth/iso-mint`'s `corner_cut` as the change. That was not
bisected. The `zero_of` reading the row describes (no corner named for a
line a rounding inside the cell) is unchanged, by inspection.
