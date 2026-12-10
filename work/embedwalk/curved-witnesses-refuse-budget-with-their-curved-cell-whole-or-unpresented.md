---
id: curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented
kind: issue
title: Curved faces' cells beside crossing carriers still refuse Budget(Depth): the face fills the cell, the cell is clear of the boundary, or no presentation reads it
status: open
opened: 2026-12-10
priority: P1
cost: M
---


## Finding

The witnesses of
`the-box-test-and-curved-faces-read-a-cells-carrier-where-its-faces-part-is-asked`
still refuse `Budget(Depth)` once a curved face's cell is read as its
face's part (`injective::chart_part_rects`,
`crates/topo/src/injective.rs:3708`, read by `parted_on_faces` at
`crates/topo/src/clearance.rs:5313`). The part is read where it can
be; on these witnesses it is not what holds the pair open.

## Measured (2026-12-10, `embedwalk/curved-part-probe-trace`, MEASUREMENT ONLY)

Hosted probe run 48638536048: the gate's ask logged and passed, and
every curved cell whose ball holds its face's boundary, or narrower
than `1e-6`, logged with what its part read. `whole` is a part whose
rectangles cover the cell; `unread` is a cell no presentation with
nothing held out reads (`present_chart` with no near edge or vertex,
`crates/topo/src/injective.rs:5195`, refusing).

| test (`sweep`) | refusing pair | the curved face's cells |
|---|---|---|
| `review_arm_vs_reach_probes::review_curved` | Cylinder `6v1` / Plane `9v1` | none logged: every cell is clear of its face's boundary, so the face is the whole cell |
| `reach_wall_chord_rows::a_vertex_on_a_curved_face_is_confirmed_by_its_trim` | Cylinder `3v1` / Plane `6v1` | none logged, as above |
| `a_box_along_a_fillets_line_arc_junction::a_box_along_an_inflection_ruling` | Cylinder `6v1` / Plane `10v5` | 578 logged, every one `whole`: the cell holding the ruling's two lines has their vertex `25v1` at its corner, so the face fills it. The gap is the concave wall's sag off `y = 1` (about `1e-7` at the plane part's end), not a part |
| `a_split_through_a_wrap_edges_vertex::a_boolean_through_a_strut_vertex_keeps_one_face_where_the_piece_goes_round` | Cylinder `2v1` / Plane `5v3` | 164 of `2v1`'s cells `unread` (three or four edges and one to three vertices in reach); 4 cut |
| `band_turn_overrun_fillet::the_sweep_builds_every_convex_overrun_at_the_probes_closed_forms` | Cylinder `5v3` / Plane `8v1` | `5v3`: 488 `unread`, 58 empty, 46 cut, 36 `whole` |
| `band_mixed_chain_across_a_cut::a_{chamfer,fillet}_band_crosses_a_posts_cut_as_one_face_at_interval` | Plane `1v1` / Cylinder `5v1` | `5v1`: 230 `whole` (two edges and their vertex), 16 empty, 12 `unread` |

The gate's asks on those six tests read the same verdicts with the
curved part as without it (runs 48632057940 → 48632079143, and main `33ba70962a` → PR 8923's head, 48641720505 → 48641732182). Only
`review_6020_seam_probes::review_6020_seam_poses` moved: 8 of 944 asks at
Plane `4v1` / Cylinder `7v1` and Cylinder `1v9` / Plane `4v1` went from
`Budget(Depth)` to `Uncertified { Departure }` at a vertex.

So three causes remain, none of them a part read whole where a smaller
one is presented:

1. **The face fills the cell** (`review_curved`, the trimmed vertex,
   the inflection ruling, the chain rows): the pair's true gap is
   smaller than the cell's curvature lets one support direction see.
2. **No presentation reads the cell** (the strut vertex, the fillet
   overrun): a curved cell with several edges and vertices in reach.
3. The 6020 seam's departure at a vertex, once parted at depth.

Each wants its own trace before a fix.
