---
id: plane-faces-meeting-at-a-corner-across-crossing-carriers-are-not-parted-on-their-faces-beside-the-shared-cell
kind: issue
title: Plane faces meeting at a corner whose carriers cross past it: beside the shared cell parted_on_faces reads one side whole (unpresented) or as a non-empty part of a cell off its face, so the pair halves to the depth floor
status: open
opened: 2026-12-10
priority: P1
cost: M
---


## Finding

From the residue trace of `budget-refusals-on-valid-bodies-at-the-merged-gate`
(2026-12-10). The harness is the gate's ask on main `e4ad0b1383`, logged and
passed, with a per-pair trace (`embedwalk/residue-trace-probe`, MEASUREMENT
ONLY). Runs 48540071534, 48543410160 and 48545622206 (sweep), and
48538232207 (topo). For the refused pair the trace logs:
- both cells' regions;
- what `parted_on_faces` read on each side;
- the shared set and both cells' `Local`;
- the two carriers sampled over the cells (9 × 9 each) and their nearest
  approach.

**The shape.** Two plane faces share an edge or a vertex and meet at
30° to 90°. Their carriers go on crossing past the shared cell. The
refused pair is a cell of each face next to the shared cell, but the
shared cell is not in both cells' reach (`Near` empty), so the pair goes
to the distance path (`distance:lo-at-or-below-zero:shares-a-cell`). The
carriers' samples over the two cells come within 4e-8 to 9e-5 m, cells
being 1e-6 to 2e-3 m. So the cell boxes meet at every depth, and
`separated_by_support` finds no gap. `parted_on_faces` is the reading
that should part them, and it does not: on each witness one side is read
as its whole cell, and the other either whole or as a non-empty part.
The pair halves to `Budget(Depth)`.

## Witnesses (traced)

- `sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_the_junction_at_rest`:
  - **The faces.** `6v3` is the plane `z = 0`, a pentagon with corners
    (0.5, 0.5), (1, 0.5), (1, 0.8), (0.8, 1), (0.5, 1).
    `12v5` is the plane `y = 1`, an L with the notch `x ∈ [0.5, 0.8]`,
    `z ∈ [0, 1]`. They share the edge `26v1`, from (0.5, 1, 0) to
    (0.8, 1, 0).
  - **The refused cells.** `6v3`'s cell is `u ∈ [0.81201, 0.8125]`,
    `v ∈ [0.99902, 1]` (`u = x`, `v = y`). It lies on the carriers'
    crossing line `y = 1, z = 0`, about 8e-3 outside its face, past its
    diagonal edge `30v3`. `12v5`'s cell is inside its face
    (`CellRegion::Inside`) and holds none of its boundary.
  - **What was read.** `cell_region` reads `6v3`'s cell `Undecided`, and
    its `Local` keeps `30v3`, although the sampled cell stands 8e-3 from
    that edge with a reach of about 5.5e-4. `parted_on_faces` reads
    `6v3`'s part as four corners, not empty, and the partner whole.
    Why the off-face cell is neither `Outside` nor an empty part is not
    traced.
  - **The same shape** in `a_box_along_the_junction_turned` and
    `a_box_along_an_inflection_ruling` (`2v1`/`14v1`, 90°).
- `sweep` `join2_r1_probes::unions_through_ring_vertices_and_like_far_ends_build_sound`:
  `2v1`/`5v1` share only the vertex `13v1` and meet at 90°. `2v1`'s cell
  holds two of its edges and the vertex, and is read whole (no part);
  `5v1`'s cell is read as a part of four corners.
- `sweep` `review_arm_vs_reach_probes::review_tilted`: `8v7`/`10v1` share
  only the vertex `23v1` and meet at 89.9°, with cells of 1.4e-6 and
  8.9e-7. The parts read are four corners and whole.
- `topo` `a_vertex_read_by_two_sector_passes::a_partner_tipped_off_the_face_builds_sound_or_refuses_typed_at_every_pose`:
  `Budget(Pairs)`, `7v3`/`9v3` at 30°. 65,511 of its 65,521 splits are on
  this distance path (`shares-a-cell`). Its parts were not read: the run
  predates that note.

## Related

- `the-box-test-and-curved-faces-read-a-cells-carrier-where-its-faces-part-is-asked`
  is the same exit where one side is curved. Its whole-cell read is by
  design there.
- `two-readers-decide-a-cell-holds-no-point-of-its-face`.
- PR 8707's `parted_on_faces` parted the fin crown's share-nothing pairs.
  These pairs share a cell, and one side's part is unread or read
  non-empty.
