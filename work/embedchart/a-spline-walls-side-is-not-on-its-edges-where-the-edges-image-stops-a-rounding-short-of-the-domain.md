---
id: a-spline-walls-side-is-not-on-its-edges-where-the-edges-image-stops-a-rounding-short-of-the-domain
kind: issue
title: a spline wall's side is not read as on its edge where the edge's image ends up to 2e-15 short of the knot domain
status: open
opened: 2026-12-28
priority: P2
cost: E
---

## Finding

Found by EMBEDGATE's unit on the cover's ends
(`the-covers-want-is-taken-few-ulps-in-at-each-end`).

A loft's or a sweep's wall is presented whole, its rectangle the knot domain
`[0, 1]`. An edge along one of its sides ends at the wall's corner, and its
image there may stop up to 2e-15 short of `1`. An edge covers a side only as far
as it certainly reaches (`crates/topo/src/injective.rs`, `covered`), so the side
is not said to lie on its edge (`on_edges`, in `present_chart`). The joint does
not reach the domain's end by itself: a spline net's chart joins no two edges
(`Lines::joined`), and a joint's box is read off the edges' ends, all of which
stop short here.

**No verdict rests on it.** Of the bodies asked at 1e-9, the sides that stop so
are of `an_embedded_triangle_loft_holds`, `a_lofted_wedge_0_kiss_holds…`,
`a_long_helical_sweep_certifies…`, the two arc spines, the carvetail loft and the
half-turn helix's caps. Each answers as it did when the cover allowed a few ulps.

## What closes it

The domain's corner read as the edge's own joint, by its vertex's key and measured
as `JointEnd` measures one, or a body whose verdict wants the side on its edge.
