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
- a circle or an ellipse that leaves the vertex tangent to the ray, as a slit's
  conic keel can its quarter;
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

## What was tried (2026-12-26, ε 1e-9)

`crates/sweep/tests/long_edges_drawn_over_two_tied_solids.rs`, by `DRAWS=60`: two
solids that touch, one leaning into or off the other by 0.3 to 0.9 ε as far
as they run, cut, united and met with a prism whose edge runs 30 either way
through the touch, in either order, each classed against the same over flush
solids. Seed 1, 60 tools a pose; the lofts on `main` and two of the loft poses
with the cure took 16.

| Pose | On `main` | With the cure | Refuse where flush builds, `main` / cure |
|---|---|---|---|
| blocks end to end: at a corner, a side, a reflex corner | 43 of 400 | 0 of 473 | 135 / 62 |
| walls side by side: planar, drilled | 153 of 426 | 0 of 426 | 50 / 50 |
| a cylinder's wall on a plane, on another, in its socket | 81 of 376 | 0 of 376 | 70 / 70 |
| the same with their tops cut askew | 133 of 375 | 0 of 375 | 116 / 116 |
| a cone's wall in its socket and on its tangent plane, along it and at its ends | 148 of 499 | 0 of 499 | 173 / 173 |
| round bars end to end: half round, a shaft with a flat, half elliptic, a spline barrel | 168 of 725 | 0 of 805 | 146 / 66 |
| discs and stadiums end to end, at the rim | 53 of 209 | 0 of 251 | 91 / 49 |
| a rod cut askew, at the ellipse | 26 of 246 | 0 of 392 | 204 / 58 |
| lofts at a spline edge and on a spline wall | 5 of 35 | 0 of 116 | 0 / 0 |
| slits' tips, foot to foot and over a corner | 29 of 385 | 0 of 385 | 141 / 141 |

Each count is of pairs whose classes differ, of those where both build.

Reflex corners, drilled and curved walls, the ellipse, the splines, the slits and
the round bars were each wrong with some earlier version of the cure, which did
not yet read that boundary. So the list above is what to suspect, though no wrong
class is known at any of it.

**What the draw says little about**: at a spline, seven pairs in eight refuse over
flush solids too, so few are compared. A slit's tip over a face with no vertex
there refuses always (`VertexReadTwice`).

## Done when

Each case of the list has a pose driven through a Boolean, and either reads as
over flush solids or has a run.
