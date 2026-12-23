---
id: on-cell-side-reads-the-raw-cell-not-the-rectangle-clipped-to-the-extent
kind: issue
title: on_cell_side reads a clip's line against the raw cell, not the rectangle clipped to the face's extent
status: open
opened: 2026-12-05
priority: P3
cost: C
---

## Finding

Found by `embedchart/clip-end-k` (designer A of the clip-end pair,
`origin/embedchart/design-clip-end-A`, flagged it unsure; measured
there with `PROBE_CLIP`).

`crates/topo/src/injective.rs`, `on_cell_side` (read by
`present_chart_in`'s `sides_are_the_faces` and the merge) takes the
cell's side from `cell`, the raw cell, while `present_chart_in` has
already clipped the rectangle to the face's sheet (`within`, `(x, y)`).
A clip whose line is the clipped rectangle's own side, but lies inside
the raw cell by a rounding, reads as cutting.

Witness on main (`a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`,
turned about a generic axis, `Interval`, the bore wall `1v11`): the cell
`u ∈ (−5e-324, 3.07e-3)`, `v ∈ (−3.44e-15, 9.77e-4)`, its rectangle
`v ∈ (0, 9.77e-4)` (the extent's `v = 0`); the clip `YLo` at `v = [0, 0]`
(the floor arc's line) reads `on_cell_side = false` because the raw
cell's `v` side is `−3.44e-15`. Since `embedchart/clip-end-k` that cell
no longer reaches the guard (the floor's end at the seam is read as the
corner and its line does not reach the cell), so no known witness
refuses on it today.

## What a fix needs

Decide whether the side a clip is the cell's own is the raw cell's or
the rectangle's. The rectangle is the face's part of the cell, which is
what the clip bounds; reading it there could read more clips as open
(`Clip::open`) and so certify more, so it wants a soundness argument and
a red row, not a probe.
