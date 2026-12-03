---
id: a-short-shared-edge-between-two-corners-is-read-by-no-corner-reading
kind: issue
title: a cell holding both ends of a short shared edge, a corner at each, is read by no presentation: every corner reading admits the read edge's own far end nowhere in reach
status: closed
opened: 2026-12-03
priority: P0
cost: M
branch: embedcorner/short-shared-edge
pr: 8126
closed: 2026-12-03
---


## Finding

Found by EMBEDCORNER's lane `embedcorner/short-other-edge`
(2026-12-03), the remainder its unit
(`a-corner-whose-other-edge-is-short-reads-no-wall-from-its-far-end`)
names: "where the read edge is itself short (a shared line edge a
rounding long between two corners), the cell holds a corner at each
end". That lane admits the far end of a corner's *other* edge
(`injective.rs`: `far_end`, in `present_line_corner`,
`present_plane_corner` and `graph_read`); the read edge's own far end
stays refused in every corner reading: the line corners because the
line's continuation past an end in `R` would leave the face free to come
round it (`present_line_corner`'s comment above `corner_beside`), the
curve reading because its run must pass both column ends
(`monotone_run`).

## What a fix needs

For a straight read edge `E` from `V1` to `V2`, both in `R`, with other
edges `O1` at `V1` and `O2` at `V2`, the line reading's argument goes
through unchanged if each `Oi` is read leaving its vertex into `E`'s face
side and staying there within `R` (`leaves_line` from each end): then
`R`'s part past the line and the line's continuation past both ends hold
no boundary. The plane corner and the coordinate-line corner each take a
second `leaves_line` from `E`'s far end. It does not carry to a curved
read edge (a curve's run stops at both ends). Where the two faces of the
pair read the shared edge with corners of different kinds the pair needs
both: the window cut's plane meets a circle at one end and a line at the
other (a line-line corner at `V2`, which `leaves_line` does not read),
and its cylinder a coordinate-line corner at one end and an ellipse at the
other.

## Evidence

Measured on `embedcorner/short-other-edge-measure` (census door,
`TMP_GATE`, `f64`):

- `mesh winding_rows::a_band_narrower_than_its_clearance_meshes_within_its_certificate`
  (14 E, 3 R before and after): once the short-other-edge unit reads the
  corner at `5v3`, the solid's refusal moves to this shape: cylinders
  `6v3` × `7v1`, both `Local` at `beside_curve`'s last arm, depth 40, the
  shared ruling `7v1` (`v` 0.726849–0.727419) with both ends `6v3`, `7v1`
  shared and in the cell, the ellipses `11v1` / `13v3` (face `6v3`) and
  `10v3` / `14v1` (face `7v1`) leaving them.
- `reach_split_gate_window::a_cut_clear_of_the_faces_window_splits`
  (before and after): plane `1v1` × cylinder `8v3`, both `Local` at the
  last arm, depth 40: the shared line `11v1` (1.08e-4 long) between `7v1`
  and `14v1`, both shared and in the cell; on the plane the circle `10v1`
  at `7v1` and the line `19v1` at `14v1`; on the cylinder the parallel
  `7v1` at `7v1` and the ellipse `23v1` at `14v1`. The same with plane
  `2v1` × cylinder `10v3` across the line `4v1` (1.63e-4).
- The same test, a second solid: before the short-other-edge unit it
  refused at plane `3v1` × torus `4v1` (the shared circle `6v1`, the
  short line `13v1` at `3v1`, the line `18v3` leaving `13v1`'s far end
  `9v1`). That cell is read now. The solid now refuses at plane `3v1` ×
  plane `8v3`, both `Local` at the last arm, depth 40: the line `13v1`
  (1.9e-4 long) shared between `3v1` and `9v1`, both in the cell. On
  `3v1` the circle `6v1` is at `3v1` and the line `18v3` at `9v1`; on
  `8v3` the circle `3v1` is at `3v1` and the line `25v1` at `9v1`.

## Resolution

`embedcorner/short-shared-edge` (PR 8126): `present_line_corner` and
`present_plane_corner` admit the read edge's own far end `V'` where the
cell holds it, with the one other edge `O'` at it (`far_corner`):
`R` is widened to hold `V'`, `O'` is read by `leaves_line` from `V'`
(a straight `O'` by its segment, `wall_paths`), `V'` and `O'`'s far end
are admitted, and the walls beside are read strictly off the line
(`wall_past`, past the line's near bound). The mixed kinds the row
names are carried: the plane's line-line end (the line `19v1` at `14v1`,
the line `18v3`/`25v1` at `9v1`) and the cylinder's parallel end
(`7v1` at `7v1`) are each the far end of a corner whose other edge is
curved, and `O'` may be straight.

Measured on `embedcorner/short-shared-edge-measure`: the band's solid
certifies (14 E 3 R → 17 E); the window cut reads all three named
shapes (621 E 69 R → 626 E 64 R), its remaining refusals of that kind
moving to the torus `4v1` against the cylinders across the parallel
`7v1`, a coordinate-line corner of two lines: filed as
`a-coordinate-line-corner-of-two-lines-whose-other-is-short-is-read-by-no-corner-reading`.
No witness reaches a short *curved* read edge, so no row is owed for it.
