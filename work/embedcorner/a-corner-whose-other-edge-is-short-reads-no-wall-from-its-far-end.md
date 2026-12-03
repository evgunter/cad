---
id: a-corner-whose-other-edge-is-short-reads-no-wall-from-its-far-end
kind: issue
title: a cell holding a corner and the far end of its other edge, a third wall leaving that end in reach, is read by no presentation: the corner readings admit no vertex but the corner's
status: closed
opened: 2026-12-02
priority: P0
cost: M
pr: 8062
branch: embedcorner/short-other-edge
closed: 2026-12-03
---

## Finding

Found by EMBEDCORNER's lane `embedcorner/converging-walls`
(2026-12-02), the remainder of
`a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes`.
That unit reads a corner with a third wall in reach whose ends are out
of reach (`injective.rs`: `beside_wall`'s three-wall arm; the curve
corner admits it through `beside_of` / `graph_beside`, the coordinate
line's corner through `corner_beside` / `wall_within`). Where the
corner's other edge `O` is short, the cell holds `O`'s far end too, and
the third wall leaves that end: every corner reading admits no vertex
in reach but the corner's (`beside_of`, `corner_beside`,
`reach_holds_only`), so the cell is read by nothing and refuses at
`beside_curve`'s last arm at depth 40. A plane's line corner
(`present_plane_corner`) admits no third wall at all yet.

## What a fix needs

The corner reading with `O` read up to its far end `F` and the next
wall from `F` read as a wall: `O` decided on the read edge's face side
over its whole length in `R` (not only leaving the vertex), `F` and the
wall from it decided off the region past the read edge, and the plane
corner's affine frame reading the third wall as the chart corner does.
Where the read edge is itself short (a shared line edge a rounding long
between two corners), the cell holds a corner at each end, the strip's
end presentation's shape.

## Evidence

Measured on `embedcorner/converging-walls-measure`:

- `band_turn_overrun_fillet::a_fillet_turn_builds_at_the_chamfers_band_and_escalates_in_its_own`
  (10 E, 2 R): cylinder, the ruling `21v1` (shared) and the short
  ellipse `20v1` at `13v1`, the ellipse `8v3` leaving `20v1`'s far end
  `14v1`.
- `band_turn_overrun_fillet_model::the_model_reads_the_box_corner_by_hand_and_every_witness`
  (67 E, 4 R): plane, the line `21v1` (shared) and the short circle
  `20v1` at `14v1`, the line `19v1` leaving `13v1`.
- `reach_split_gate_window::a_cut_clear_of_the_faces_window_splits`
  (621 E, 69 R): the shared line `11v1`, a rounding long, between two
  corners (`7v1`, `14v1`) both in the cell; and the circle `6v1`
  (shared) with the short line `13v1` at `3v1`, the line `18v3` leaving
  `9v1`.
- `mesh winding_rows::a_band_narrower_than_its_clearance_meshes_within_its_certificate`
  (14 E, 3 R, the same before the unit): cylinder, the short ruling
  `8v1` from the shared vertex `5v3`, where the shared ellipse `13v3`
  meets it, to `8v1`, where the ellipse `11v1` leaves; the plane
  `Of(Curve(past))`.
- `split_section_rings::a_plane_through_a_seam_corner_is_one_section_face_per_half`
  (24 E, 4 R): a corner at the shared vertex `3v1` of the ellipse
  `18v1` and the parallel `6v1`, the shared ellipse `16v1` beside it;
  not read further.

## Closed

`embedcorner/short-other-edge` admits a corner's other edge's far end
`F` in reach, and the wall leaving it as a wall beside, in each corner
reading that decides that edge strictly on the read edge's face side
over its whole length in `R` (`far_end`): the coordinate-line corner
(`present_line_corner`, `corner_beside` over the corner's vertex and
`F`), the plane's line corner (`present_plane_corner`, which now also
reads walls beside, each decided at `y > 0` in `R`), and the curve
reading where its straight other edge leaves onto the face's side
(`graph_read`'s first `clear`, `beside_of`). `F` is not admitted where
the other edge is on the run read (a conic's next arc, one run through
the vertex). Measured through the census door: the fillet turn's and the
mesh band's corner cells are read, and each solid's refusal moves
elsewhere. The box-corner model's arc is too short for `leaves_line`'s
per-piece metering (evidence added to
`work/embed/five-more-injectivity-margins-are-levered-at-a-cell-of-the-sweep.md`).
A read edge short between two corners is
`a-short-shared-edge-between-two-corners-is-read-by-no-corner-reading`.
