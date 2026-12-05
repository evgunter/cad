---
id: a-cell-past-a-vertex-only-by-the-faces-own-box-reads-the-curve-continued
kind: issue
title: A cell whose column reaches past a vertex only by the face's own chart box (another reading of the vertex) reads the alone curve continued past it, so the tie bar's two plane-torus asks still refuse past V
status: open
opened: 2026-12-05
priority: P2
---


## Finding

Traced by `embedchart/curve-ulp-past-v` (2026-12-05) on the tie bar
(`germ_plane_torus_frame::a_nearest_tie_in_band_on_a_bar_across_the_hole_escalates_by_name`,
the donut against the bar `x = 0.0053`, `w = 0.277`). That unit
records a stop at the vertex `V` for a curve read alone through a
corner where `graph_read`'s columns end exactly at `V`'s own chart
reading (`Graph::stops`). One of the three refusals then leaves the
`graph_run` past-V exit (for `graph_of:unsigned`). The other two
still exit there, at the cell
`u = (-0.2770000000000007, -0.2748359375000007)` on the plane face:
`V`'s reading is `u ∈ (-0.277, -0.2769999999999996)`, so the cell's
column end lies 7e-16 past it. That end is the plane face's own chart
box (the bar's side `y = -w`, rounded outward), not a cell that
reaches past `V` into the face: in exact arithmetic no point of the
face lies past `V` on `u` there. The plane curve's parameters run 4
ulps past `V`'s (`-1.3915898976917602` against `-1.3915898976917611`).

## The question

Whether the strip between `V`'s reading and that box bound may be
bridged as `Along::ending` bridges a side's stop: as two readings of
one vertex (the box is the hull of the face's boundary readings, `V`
the extreme one), or only where the column end is the curve's own
reading of `V`, as now. The first certifies more. Its soundness
needs that no face point lies in the strip, which the box alone does
not certify, because it is rounded outward from the same readings. Two
defensible answers that change what is certified: reported, not
decided.
