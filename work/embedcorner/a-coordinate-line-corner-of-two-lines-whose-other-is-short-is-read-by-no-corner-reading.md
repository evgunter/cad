---
id: a-coordinate-line-corner-of-two-lines-whose-other-is-short-is-read-by-no-corner-reading
kind: issue
title: a cell at a curved chart's corner of two coordinate lines, the other line short and a curve leaving its far end, is read by no presentation: the line corner reads a curved other edge only
status: closed
opened: 2026-12-03
priority: P0
cost: M
branch: embedcorner/coordinate-line-corner
pr: 8159
closed: 2026-12-04
---

## Finding

Found by EMBEDCORNER's lane `embedcorner/short-shared-edge`
(2026-12-03). That lane lets a line corner admit its read edge's own far
end with the edge leaving it (`injective.rs`: `far_corner`, in
`present_line_corner` and `present_plane_corner`). In the window cut the
solids that refused across a short shared line move on to this shape: the
cylinder's cell at the corner of its parallel (shared) and the short
ruling, which is no longer shared, with an ellipse leaving the ruling's
far end in the cell.

`reading_in` gives a curved chart's coordinate-line corner a reading
(`Reading::Line`) only where the other edge is curved. A corner of two
coordinate lines is read by the chart's own clips (`present_chart`),
which admit no curve in reach. So with the ellipse in the cell,
`beside_wall`'s three-wall arm tries the corner of the parallel and the
ruling (no reading), the ruling and the ellipse (neither shared), and the
parallel and the ellipse (no common end), and the cell is `Local` at every
depth.

## What a fix needs

The line corner's argument does not need its other edge to be curved: a
coordinate line leaving the vertex into the face's side is a segment
`leaves_line` reads (`wall_paths` gives its path, as `far_corner` uses).
So a `Reading::Line` for a straight other edge, its far end admitted and
the curve leaving that end a wall beside, read strictly off the line
(`wall_told`), or, where the curve is in reach of `R` and leaves the far
end, read as `far_corner` reads the line's own far end. Check first how
this arm order meets the chart's clip reading for the corner of two
lines, which reads that corner where no curve is in reach.

## Evidence

Measured on `embedcorner/short-shared-edge-measure` (census door,
`TMP_GATE`, `f64`):
`sweep reach_split_gate_window::a_cut_clear_of_the_faces_window_splits`,
torus `4v1` × cylinder `8v3`, both refusing `Uncertified` at the depth
budget, `Departure`, depth 40, shared the parallel `7v1` (on the
cylinder a coordinate line, ends `4v1` and `7v1`, `7v1` shared): the
cylinder `Local`, its cell holding `7v1` and `14v1`, its walls the
parallel `7v1`, the ruling `11v1` (1.08e-4 long, from `7v1` to `14v1`,
not shared) and the ellipse `23v1` leaving `14v1`. The same shape
in 16 asks across the test's solids, 15 of them moved here by that lane
(one refused here before it): torus `4v1` against the cylinders
`5v1`, `7v1`, `8v3`, `9v1` and `10v3`, each across the parallel `7v1`,
the cylinder `Local` with a ruling 1.1e-4 to 6.5e-4 long leaving the
parallel's end and an ellipse at the ruling's far end, the cell holding
that far end (with the shared vertex, or without it).

## Resolution

`embedcorner/coordinate-line-corner` (PR 8159): `reading_in` gives a
corner of two coordinate lines on a cylinder's, cone's, sphere's or
ring torus's chart a `Reading::Line`, the other line's path its segment
(`wall_paths`), and `present_line_corner` reads it as it reads a curve:
`leaves_line` from the vertex over hull(`R`, cell), its far end
admitted, the curve leaving that end a wall beside read by `wall_past`.
The cell holding the two lines and no curve stays the chart's clips'
(`present_chart`'s curved dispatch); the reading is reached through
`beside_wall`'s three-wall arm only.

Measured on `embedcorner/coordinate-line-corner-measure` (census door,
`f64`, the window cut's rounded cylinder): all 16 asks move, 12 to
`Embedded` and 4 on to an existing exit, a cylinder against a cut plane
across the cut's ellipse, both presented and unparted.
