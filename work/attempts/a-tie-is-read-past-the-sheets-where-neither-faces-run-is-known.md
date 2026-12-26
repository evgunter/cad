---
id: a-tie-is-read-past-the-sheets-where-neither-faces-run-is-known
kind: issue
title: Where two tied faces leave a vertex and how far neither runs is known, an edge longer than both is still classed as if a wedge stood between them
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Left by `a-long-edge-over-a-tied-seam-is-named-by-a-wedge-that-no-solid-holds`
(PR 10991), whose cure reads two tied sheets only as far out as they run.

## What is left

`star::run::face_run` says how far a face runs along a corner's divider. It
gives `None`, at one value as over a box, for:

- a spiric edge (an askew cut through a torus) that leaves the vertex itself;
- a spline or a spiric that is still astride the ray at the vertex once its
  window is halved twelve times: one that is tangent to the ray there, or that
  comes within a four thousandth of its length of the vertex;
- on a curved face, a circle or an ellipse that leaves the vertex and comes back
  to the ray, seen square to the tangent plane: the face is seen folded there;
- a curved face whose ray meets no edge, as one straight round a whole cylinder;
- an edge with no cover, null scaffolding among them.

Over a box alone, also for an edge whose meeting is not placed ahead of the
vertex, and for a spline whose window is no two points, which is not halved.

One known run is enough, since the least of the two sheets' is taken. Where
neither is known, `link::Cone::end_on_sheets` reads the side at the probe's
distance, as `main` did. A tie can then be read as a wedge of material, and an
edge's class, and with it a persistent name, can be wrong.

## What was tried (2026-12-25, ε 1e-9)

Two solids leaning into or off each other by under ε as far as they run, met,
cut and united with a tool 30 long over their shared vertex, against the same
over flush solids. Each count is of pairs whose classes differ, of those where
both build. In most poses a wrong class turns up under one of the two leans
alone.

| Pose | On `main` | With the cure |
|---|---|---|
| two stacked blocks, a convex corner | 98 of 562 | 0 |
| the same, a reflex corner, four shapes | 37 of 682 | 0 |
| two planar walls side by side | 26 of 104 | 0 |
| the same with a hole drilled through both, or one | 64 of 256 | 0 |
| a wall on a cylinder against a planar one, against such a one, in its socket | 88 of 352 | 0 |
| the same two with their tops cut askew, at the ellipse and below it | 305 of 1,388 | 0 |
| a cone's wall in its socket, against its tangent plane, and stacked on another | 253 of 2,320 | 0 |
| a rod cut askew, at a point of the ellipse | 12 of 48 | 0 |
| two lofts on a flat side, at its spline edge, and on a side that is a spline surface | 55 of 228 | 0 |
| two slits' tips foot to foot | 42 of 472 | 0 |
| a slit's tip over a block's corner | 0 of 684 | 0 |
| two discs, and two stadiums, stacked, at a point of the rim | 0 of 228 | 0 |

Reflex corners, drilled and curved walls, the ellipse, the splines and the slits
were wrong with some earlier version of the cure, which did not yet read that
boundary. So the list above is what to suspect, though no wrong class is known
at any of it.

**What the drive could not reach.** With a slit's tip over a face that has no
vertex there, every pair refuses over flush solids too (`VertexReadTwice`). Of
the rest, 99 pairs in 100 refuse at a rod's ellipse, 85 at a spline and 78 at a
cone's wall, as many as on `main`.

## Done when

Each case of the list has a pose driven through a Boolean, and either reads as
over flush solids or has a run.
