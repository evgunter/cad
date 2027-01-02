---
id: the-crease-side-of-a-corner-is-picked-by-a-splines-fitted-slope
kind: issue
title: A corner on a spline face's crease takes its normal from the side a spline edge's fitted slope points to, which its certificate does not bound
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P1
cost: M
branch: splitdoor/corner-directions
---

Found by EMBEDGATE from the code, 2026-12-24, on main `458085c7a7`, while
fixing [the self-touch reading's trust in a fitted slope](../censusread/a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing.md).
**No body has been built that shows it here.**

A spline edge's certificate bounds where the fitted curve runs (within ε of
both faces, its ends on their vertices) and says nothing of its slope. An
extra slope `s` that is gone after a length `h` strays by at most `4/27·s·h`,
so `s = 2.7ε/h` fits inside ε: at a small enough `h`, any slope does. A
direction read off the fit is no evidence.

## What reads the slope

At a vertex on a spline face's crease the face has two normals, and
`crates/topo/src/sector_face.rs` (line 536) gives `chart_normal_beside` the
directions the corner's two edges leave along to choose between them. For a
spline edge that is its fit's slope. An edge that runs near the crease and
whose fitted slope points across it gives the corner the other side's normal,
and every reading of that corner turns about it. The result is validated
afterwards, which stops an invalid body and **not a valid wrong one**.

## What a fix takes

The direction from the two faces the edge is certified on, with its error, as
the self-touch fix reads it; where the faces give none, the typed refusal this
reader already has. A conic, an ellipse, a spiric and a line keep their own.

On the crease itself the edge's own face has no one normal, so the direction
may have to come from the other face and where the edge runs.

A row: a corner on a crease whose edge is a fit with its slope turned across the
crease, whose normal must be the true side's or a refusal.

## Closed

**The premise was half right.** The side of a crease is not picked by the slope.
It is picked by where each edge's image runs in the chart, over the half of the
edge at the vertex, which is certified. The slope decided one thing: whether the
corner is convex. A corner that is not may sweep across the crease though both
its edges leave on one side of it, and then has no one normal.

An edge that bounds a spline face never takes its direction from its two faces,
since a spline face says none (`star::ground`). So a corner with a spline edge at
a crease is no longer taken as convex
(`star::Departure::by_slope`): it is read as one that may hold both sides, which
has a normal where the two agree within the band and refuses, `Crease`, where
they do not. Off a crease nothing changes.

`geom_brep`'s
`a_corner_of_unknown_directions_may_hold_both_sides_of_a_fold` is the row.
