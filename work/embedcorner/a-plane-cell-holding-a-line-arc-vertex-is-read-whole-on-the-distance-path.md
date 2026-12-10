---
id: a-plane-cell-holding-a-line-arc-vertex-is-read-whole-on-the-distance-path
kind: issue
title: A plane face's cell holding a vertex where a line meets an arc has no part on the distance path, so it is read whole against a partner across crossing carriers and the pair halves to the depth floor
status: open
opened: 2026-12-10
priority: P2
cost: M
---


## Finding

From the trace of
`plane-faces-meeting-at-a-corner-across-crossing-carriers-are-not-parted-on-their-faces-beside-the-shared-cell`
(2026-12-10; `embedwalk/plane-corner-probe-trace`, MEASUREMENT ONLY,
probe run 48553583303: the gate's ask logged and passed on main
`1d2cc6898b` plus that row's fix, each distance-path pair split at depth
24 or at the floor logged with both cells, their `Local` and the part
read).

`injective::plane_part_corners` reads a plane cell's part by
`present_plane` with no near edge or vertex. A cell holding a vertex
where a line edge meets a curved one tangentially (a fillet's
junction) is presented by none of the corner readings there, so the
part is `None` and `parted_on_faces` (`crates/topo/src/clearance.rs`)
reads the whole cell. Its partner, a cell of a face across the line's
carrier that does not hold the vertex, is beside it, so `Near` is empty
and the pair takes the distance path, where nothing parts the whole
cell from the partner.

- `sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_the_junction_turned`,
  `6v3`/`12v5` at the floor (depth 39): `6v3`'s cell
  `u ∈ [0.79980, 0.80078]`, `v ∈ [0.99902, 1]` holds `26v1` (the line
  `y = 1`), `30v3` (the arc `r = 0.2` about `(0.8, 0.8)`, tangent to it)
  and their vertex `17v1` at `(0.8, 1)`: read whole. `12v5`'s cell is
  inside its face (`Local` empty), and in model space its enclosure
  starts where `6v3`'s ends, at `x = 0.80078`. The face `6v3` there is
  `(x − 0.8)² / 0.4` below `12v5`'s plane, about `1.5e-6`, which the
  whole cell does not see. The same ask at rest builds past its
  distance path (that row's fix); turned it refuses `Budget(Depth)` on
  `5v1`/`12v5`, `5v3`/`12v5` and `6v3`/`12v5`, two asks each.
- `sweep` `join2_r1_probes::unions_through_ring_vertices_and_like_far_ends_build_sound`,
  `2v1`/`5v1` at the floor: `2v1`'s cell `u ∈ [0, 0.00915]`,
  `v ∈ [−0.5, −0.49448]` holds `4v1`, `14v3` and the vertex `13v1`,
  read whole; `5v1`'s holds one edge, read as one piece. Whether `14v3`
  is the fillet's arc (the test's L has its reflex corner at the
  fillet's far end) is not read. `4v1`/`8v3` and `6v1`/`8v3` refuse the
  same way, `8v3`'s cell holding the vertex `12v1` and two edges.

`a_box_along_an_inflection_ruling` still refuses `Budget(Depth)` on 26
asks after that row's fix and is not traced; it has its own row,
`work/embedwalk/the-inflection-ruling-box-refuses-budget-on-26-asks-untraced.md`.

## What a fix needs

A part for such a cell: the region on the line's face side and the
curve's, read through the corner as the curve readings read it
(`present_curved` through a `Corner`), or the cell clipped to the face
side of the line's carrier where the curve is decided onto that side.
Not designed here.
