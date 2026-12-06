---
id: a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner
kind: issue
title: At Interval a chart line through a reflex corner is enclosed about a hundred ulps wide, past the touch, so the cell beside the corner is cut by it and refused at every depth
status: dispatched
branch: embedchart/reflex-corner-few-ulps
opened: 2026-12-05
priority: P1
cost: M
---


## Finding

From `embedchart/reflex-present` (2026-12-05), which presents a cell
whose side holds a reflex corner's vertex (an open side,
`injective.rs`'s `Clip::open`). Its body rows
(`crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`) embed every
witness at `f64` and refuse at `Interval`, in all five poses, exactly
the ops that hold the reflex corner: the coaxial seam's `A ∪ B` and
`B − A` (two tori), the bar's and the vertex-on-the-face's `T ∪ P` and
`T − P` (a plane and a torus): 30 rows, `Refused(Uncertified,
Departure)` across a shared edge; `∩` and `P − T` embed. Main refuses
the same 30. Only the coaxial seam's is traced (below); the bar's and
the vertex-on-the-face's are pinned under the same cause untraced.

**Traced** (the coaxial seam, `A ∪ B` as built, `TMP_TR` on
`embedchart/reflex-present-measure`): `B`'s torus `4v3`, reflex vertex
`7v1` at `(π/4, −0.5236)`; the meridian `u = π/4` (edge `[6]`, the face
on `u > π/4`, its edge running up from the vertex) and the shared
parallel `v = −0.5236` (edge `[7]`, the face below it, over
`u ∈ [0, π/4]`). The cell `u ∈ (0.7850146682004775, 0.785398163397449)`,
`v ∈ (−0.524621429456624, −0.521553467880852)` is the quadrant below the
parallel and left of the meridian, which the face fills: the corner is
at its `(XHi, YHi)` corner.

- At `f64` the meridian is stored `0.7853981633974483`, within
  `few_ulps` of the cell's side: the touch reads the cell outside it,
  so only the parallel clips, and the cell is presented.
- At `Interval` the meridian's line is the enclosure
  `[0.7853981633974425, 0.7853981633974539]`, `1.14e-14` wide: about
  103 ulps at `π/4`, some fifty either side of its centre. The
  cell's side `0.785398163397449` lies inside it, so the cell reaches
  `6.5e-15` past the line's near bound onto its face side: no touch.
  The line clips (`XLo`), the rectangle becomes the sliver
  `(0.7853981633974425, 0.785398163397449)`, and its edges, which run
  up from the vertex, do not cover that side: `Local` at
  `sides_are_the_faces`, at every depth, since the grid's side stays
  in the enclosure.

**The question.** The touch is a `few_ulps` concession; the enclosure's
width is the lane scalar's. Reading the line as touching where the
cell's side lies inside its enclosure would drop face points up to
that width, a concession wider than the module's seven. A cell side
that falls inside a line's enclosure is not narrowed by splitting, so
the refusal is at every depth. Which reading is right (a concession
stated at the enclosure's width, or a presentation that keeps the whole
cell where the clip's edges do not reach its rectangle) is open.

**Reproducer:** `sweep::all a_reflex_corner_on_a_cells_side::the_coaxial_seam_refuses_at_interval`.

## Note from the grid-on-line design pair (2026-12-05)

A candidate for this row, not built: read the open side at the line's
**outward** bound ("O"), and cut at the same bound. It drops nothing,
because the rectangle's side is already moved to that bound. One
designer notes that O answers this row's "keep the whole cell" option
for an enclosure of any width. Neither the 0.7/0.9 seam nor the π/4
seam moved at `Interval` under O alone. The refusing cell there has the
π/4 enclosure 6.4e-15 outside the cell, and a window end 4e-13 off a
stored v-line. Probe: `embedchart/design-gridline-B` (`PROBE_OUTWARD`).

## Re-measured after `embedchart/grid-on-line` (2026-12-05)

The vertex on the face's `Interval` rows were not this row's: traced on
main, the torus's window starts at `u = −4.04e-14` (the slack), the
refusing cell's side lies `3.9e-14` short of the reflex corner's line
`π/2`, and that line is enclosed `1.7e-15` wide, within the touch. With
the whole-turn window and the corner cut they embed, but the mirrored
`T ∪ P` and `T − P`, which stay pinned here. Their deepest pair: a torus
cell on the corner line's non-face side, cut at the line's face-side
bound, so that it holds the whole enclosure, `1.76e-14` wide
(`[4.712388980384681, 4.7123889803846986]`, past the touch); zero
`None`, the meridian's plane `None`/`None`, the graph `None`/`Negative`. The coaxial seam's and the
bar's `Interval` rows are unchanged.
