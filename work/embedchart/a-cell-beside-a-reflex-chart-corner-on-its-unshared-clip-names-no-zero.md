---
id: a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero
kind: issue
title: A curved face's cell in the quadrant beside a reflex chart corner, the vertex on its one unshared clip and the shared line outside it by the touch, names no zero and is split to the depth floor
status: closed
closed: 2026-12-07
pr: 8667
opened: 2026-12-06
priority: P0
cost: M
---


## Finding

Traced by EMBEDCHART's lane `embedchart/departure-planar-edge`
(2026-12-06), on `embedgate/gate-measure` with main `155ff74153` merged
(`origin/embedchart/departure-planar-edge-measure`, `TMP_TRACE`; each
chart line's placement and `present_chart`'s clips and corners logged
at the refusal). Ground: `zero_of` and `rect_corners` in
`crates/topo/src/injective.rs`, this track's.

**Witnesses** (the cheapest test of three census buckets, all tangent
pairs, the shared ruling classed `Seam` by tier 3):

- `editor-core::all intent_s6_d_tangency::a_boss_on_a_revolved_band_is_unproven`
  (Plane/Cylinder edge): cylinder `5v7` against plane `3v3` across the
  ruling `17v1`, vertex `9v1` at chart `(π/2, −0.5)`, read on the copy
  a turn up. The cylinder's cell is `u ∈ (7.852958980115893,
  7.853981633974484)`, `v ∈ (−0.5, −0.4990234375)`.
- `editor-core::all intent_s6_d_tangency::a_tangent_arc_leaving_the_trace_proves`
  (Cylinder/Cylinder edge): cylinder `7v3` against cylinder `3v3`
  across `20v1`, vertex `11v1` at `(π/2, 0.5)`, cell `u ∈
  (1.569262346007011, 1.5707963267948966)`, `v ∈ (0.5, 0.5009765625)`.
- `editor-core::all intent_s6_e_traced_on_a_face::a_hole_parallel_to_the_face_by_value_only_asks_for_the_axis`
  (Cylinder/Plane edge): cylinder `3v1` against plane `9v1` across
  `12v5`, cell `u ∈ (1.569262346007011, 1.5707963267948966)`, the same
  shape by its presentation (`zero=None`, `refine=First`).

**The shape.** At the vertex the cylinder's boundary turns a reflex
corner: the shared ruling leaves along `u = π/2` for `v < −0.5` with
the face on `u > π/2`, and the unshared arc along `v = −0.5` for
`u < π/2` with the face above it (the first witness's boundary, its
seven edges logged). The cell is the quadrant beside the corner on the
arc's face side: the arc is its `YLo` clip, holding the vertex; the
ruling's line is placed `[7.853981633974483, 7.853981633974484]`,
side `XLo`, and read `outside` by the touch (the cell's `XHi` side is
at it, the cell on its far side), so it is no clip; the face holds the
whole rectangle.

**Why no zero.** `zero_of`'s rule 3: the vertex is loose (no zero side,
the arc not shared). It is no corner of two clips (one clip holds it);
`rect_corners` lists `(11v1, (XHi, YLo))` on the second witness, but a
rectangle corner is named only "at a loose vertex on no clip", and the
arc's clip holds it; and the side through the vertex is read only
"where the pair shares no edge in reach", and the ruling is in reach.
So `Zero::None`. `sign_on` reads a `None` presentation by `ψ`'s value
over the rectangle, and every separator offered vanishes at the vertex
the rectangle holds: the plane through the ruling and the graph read
`None` on the cylinder, `At(Negative)` on the plane (first witness:
rate `9.0e-5`). `needs_smaller` reads the shared ruling in the cell
with no zero, `refine` names the cylinder, and every child keeps the
corner: `Budget(Depth 40)`, reported `Uncertified { arm: Departure }` on
the ruling. On the first witness `rect_corners` lists nothing at all
(the cell is on the copy a turn up); why is untraced.

**What would read it.** The corner point at the vertex,
`Zero::Point(XHi, YLo, v)`: both axes leave the vertex into the
rectangle, which is the face's (the quadrant beside a reflex corner is
the face's whole), and the point claims only the vertex. That is PR
8336's reading of the opposite quadrant
(`a-cell-in-the-quadrant-opposite-a-reflex-chart-corner-names-no-zero`),
extended to a vertex on one clip whose edge is not shared. Whether the
separators then part a tangent pair at the vertex is not measured: the
heading bisector through a `Seam` ruling must lean across the common
tangent plane, not along it.

## Read by `embedchart/reflex-unshared-clip` (2026-12-06)

`zero_of` names the corner point where one clip holds the vertex: a
`rect_corners` corner (the touch unchanged: each line at the cell's side
or outside it by `few_ulps`, never inside) at a loose vertex held by
exactly one line clip whose side is one of the corner's two, where the
pair shares an edge in reach. With no edge shared in reach the side
through the vertex is read, as before
(`a_vertex_on_a_clip_is_its_side_through_not_the_corner`).

**The first witness stays refusing here.** On the copy a turn up the
ruling's line is placed `[7.853981633974483, 7.853981633974484]`, an
ulp wide, and the cell's `XHi` is `7.853981633974484`, `5.8e-16` past
`5π/2`: the line lies an ulp inside the cell. `present_chart` reads it
outside the cell by the touch's other sense (a cell reaching no more
than `few_ulps` past a line onto its face side), but `rect_corners`
keeps the stored touch's sense only, so the vertex is no corner of the
rectangle and the zero is none. That is not a period-handling defect:
the line is enclosed right, and the cell's dyadic bound lands past the
true line on that copy (on the stored copy, `f64(π/2)` is `6.1e-17`
short of `π/2`, the other two witnesses' case).

**No witness turns on this alone.** With the corner named, the second
and third witnesses' cylinders read `None` under every separator: the
plane through a tangent ruling leans off the tangent plane by about a
cell's eighth, `no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth`
(EMBEDSMOOTH). The Cylinder/Cylinder witness is certified at its vertex
and then refuses on the distance walk, a tangent neighbour pair with no
shared cell in reach
(`a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor`,
EMBEDWALK).

## Closed (2026-12-07, PR 8667)

The zero-naming rule landed: where an edge is shared, a cell beside a reflex chart corner with the vertex on its one unshared clip names the corner. Its soundness rests on the one-way touch, (c). Condition (a) is hygiene. The shared-edge gate is a liveness choice. Dual-checked by one Opus reviewer (APPROVE-WITH-FIXES, no MUSTs, all fixes applied). Mutants: the rule dropped turns 5 rows red; (a) dropped, 1; the touch read both ways, 3; the gate dropped, 1. As Step 1 measured, it turns none of the departure umbrella's tests alone: they wait on EMBEDSMOOTH's Seam separator and EMBEDWALK's distance walk. The curved twin `sharing` is filed as `a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run` (P2).
