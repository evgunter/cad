---
id: extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment
kind: unit
title: Loft and sweep mint the exact wall of an ellipse or spline segment
status: parked
opened: 2026-11-22
priority: P1
cost: H
parent: an-ovoid-cannot-be-authored
blocked_on: [a-spline-segment-extrudes-to-its-exact-wall]
---



Part 3's other sweeps (`an-ovoid-cannot-be-authored`, Ev PR 7289):
extrude, loft and sweep of an ellipse or spline segment mint its exact
wall.

The extruded ellipse arc is an elliptic cylinder, a surface kind (Ev, PR
10337), and `an-extrusion-along-a-tilted-direction-refuses` (LATHE) builds it
with its one mint. This unit has the rest.

## What is true when it is done

- Loft and sweep sections
  holding an ellipse or spline arc mint their NURBS walls. Each builds
  and is at rest at every lane scalar; until then each refuses typed
  (row 2) naming this unit.
- **The loft's advice for an ellipse comes with its wall.** Until then
  `skin::check_shapes` (`crates/sweep/src/skin.rs`) refuses a section with
  an ellipse arc before it counts vertices. With the wall, that check goes,
  `LoopForm` gains the ellipse, which takes any count as a circle does, and
  its author is told to draw it as that many ellipse arcs. The advice also
  needs the pairs of an ellipse arc, since a loop of several refuses at
  validation (`profile-validation-reads-an-ellipse-arcs-pairs-on-the-planar-reader`).

## Rows and ground

- Crosses LATHE and STRUT (`extrude.rs`), LOFTMATCH (`loft`). Announce
  on their logs.
- Review: **single (FULL)**.

## Split, 2026-12-24

The extruded spline segment is `a-spline-segment-extrudes-to-its-exact-wall` (NEWVERBS, P0), since a letter
needs that part alone. This row keeps the rest.
