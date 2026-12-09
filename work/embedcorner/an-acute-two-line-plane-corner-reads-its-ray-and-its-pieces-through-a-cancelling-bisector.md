---
id: an-acute-two-line-plane-corner-reads-its-ray-and-its-pieces-through-a-cancelling-bisector
kind: issue
title: An acute two-line corner of a plane face is read through a bisector that cancels: Structural at its vertex, Local along its edges, and a sine levered off the edge by half the angle
status: closed
closed: 2026-12-07
opened: 2026-12-06
priority: P0
cost: M
branch: embedcorner/acute-corner-quadrant
---


## Finding

Traced by EMBEDCHART's lane `embedchart/departure-planar-edge`
(2026-12-06), on `embedgate/gate-measure` with main `155ff74153` merged
(`origin/embedchart/departure-planar-edge-measure`, switches `TMP_TRACE`,
`TMP_RAY`, `TMP_QUAD`), dev profile. Ground: the plane face's boundary,
`present_plane`'s two-line corner (`pieces`) in
`crates/topo/src/injective.rs`, which is EMBEDCORNER's by the seam in
`work/embedchart/program.md`; filed here as the brief asked, to be moved
if EMBEDCORNER takes it.

**Witness.** `topo::all
contact9_side_codes::a_pierce_reads_a_dipping_edge_at_its_far_vertex`,
the `1 mm edges` pose, its ∩ at the Boolean's gate: plane `5v3` against
plane `7v5` across edge `5v3`, near vertex `9v1` (the needle's tip at
the origin). The ∩ is the needle's sliver below `z = 0`, whose faces
meet at the tip at interior angles of about `7.1e-8` rad (face `5v3`:
edges `(-3.54e-7, 10)` and `(3.54e-7, 10)` from the tip, chart metres)
and `5e-8` rad (face `7v5`: `(10, 0)` and `(10, 5e-7)`). It refuses
`Uncertified { shared: Edge(5v3), arm: Departure }` at depth 2,
directly, with no split.

**Three readings fail, each a cancellation in the corner's frame.**

1. **The spike test** (`pieces`, `ray_inside`, site
   `SELF_INTERSECTION_CORNER`). The ray is `u1 + u2`, the sum of the two
   edges' unit toward-face normals, which are opposed to within the
   angle, so its component along them is a difference of two
   enclosures of 1 and keeps only their roundings (about `6e-15`)
   against a true `0`. `lean(ray, u)·|e|` is then read
   `[-5.9e-7, 1.3e-6]` on face `5v3` and `[-6.7e-7, 1.2e-6]` on
   `7v5`, against true values `sin(θ/2)·|e|` of `3.5e-7` and
   `2.5e-7` m, hundreds of bands. Both faces read
   `Structural(Stuck::at(9v1))`, `stuck_together` holds, `lens` finds
   none, and `first_order` refuses at once (its `lens` exit).
2. **The pieces' coordinates** (`cone`). With the ray read from the
   edges' own directions (`t1 + t2`, which do not cancel at an acute
   corner; switch `TMP_RAY`), the vertex cell presents and the walk
   splits along the edge, to `Budget(Pairs)` at 65,536. Every cell
   there is `Local`: `coords` solves the cell in the oblique frame
   `(e, r)`, whose determinant is `sin(θ/2)·|e|²`, so a cell
   `7e-7` m across the edge reads `x ∈ [-1.0, 1.0]` where the truth is
   about `0.24`, and `(1 − x)·|e|` is never positive.
3. **The sine** (`parts`). With `x` and `y` bounded by the cell's
   orthogonal projections onto `ê` and `r̂` instead, the pieces present
   and the bisector plane signs the two faces opposite, but at rates
   `1.35e-8` and `9.6e-9`: the rates are per piece axis, and the
   piece's `y` axis (the ray) runs `θ/2` off the edge, so the sine
   across the zero side is `sin(θ/2)` times the true one. Their sum
   over the extent (`5e-7` m) is far under the band, and the pair
   splits to the budget again.

**What reads it.** At a corner decided convex and acute (`to1·to2 > 0`,
each edge on the other's face side, read as interval signs), the
sector lies in the quadrant of either edge and its toward-face normal.
Presented as ONE piece in that orthonormal frame, on the shared edge
where one is shared (its zero that edge's side), else on either edge
with the vertex's point as zero, its extents the cell's orthogonal
projections on the two axes, the ∩ certifies (switch `TMP_QUAD`: the
test goes on to the −, in 0.4 s). The quadrant is a superset of the
face's part of the cell, as every presentation is; the spike test there
is the cross product `to2·n1`, which does not cancel. No new ε
concession, no design ruling. A unit should still state why the
quadrant's points past the other edge, which are off the face, are
signed by every separator that signs the face (they are in the face's
plane on the same side of the shared edge).

**Only where the corner's edge is shared.** At a vertex the pair shares
alone, the quadrant throws away the wedge: `planes_through` leans its
plane off both corners' axes (`wedges_apart`), and two 90° quadrants at
a near-coincident vertex pair get no plane. Tried on every acute
corner, the quadrant turned `control ∩` of
`contact9_side_codes::a_near_coincident_pair_at_a_corner_refuses_typed`
(green at base) into a refusal at that vertex. Restricted to corners
one of whose edges is shared, with the edges' bisector (`t1 + t2`) and
the orthogonal-projection bounds kept for the two-piece sector
elsewhere, every `contact9_side_codes` and `sliver_shell_role` row
passes but the two that then stop at the far-end face below the depth
floor.

**Reach in `topo::all`** (ci profile, gate on, every refusal traced):
7 tests refuse here (5 `contact9_side_codes`, 2 `sliver_shell_role`),
all at the spike test, all at depth 2 with no split. With the trial
reading, 5 go green and 2
(`a_pierce_reads_a_dipping_edge_at_its_far_vertex`,
`a_vertex_pair_reads_a_dipping_chord_at_its_far_vertex`) refuse next
at `a-plane-face-whose-every-vertex-lies-in-one-cell-is-read-by-no-presentation`.

**Not this row**: the same test's − then refuses at the needle's far
end at the depth floor, a whole 500ε triangle face in one cell
(`a-plane-face-whose-every-vertex-lies-in-one-cell-is-read-by-no-presentation`).
