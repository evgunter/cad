---
id: a-rim-glued-away-leaves-its-crossings-with-a-tools-line-as-vertices
kind: issue
title: A rim that the merge glues away leaves a vertex where a tool's line on the wall crossed it, and which lines have one turns on the tool order
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Witness

Two rods of radius 3, stacked end on end (heights 0 to 2 and 2 to 4) and united,
less two prisms that each have an edge on the wall from inside, at 90 and at 250
degrees about the axis. Through Python, at `f64` and the default ε.

- Tools in the order (90, 250): the body has two vertices at (0, 3, 2), on the
  line at 90 degrees where the rim between the rods was, and none on the line at
  250.
- In the order (250, 90): two at (-1.03, -2.82, 2), and none on the line at 90.

The faces, edges and vertices agree in number and the volume agrees. The names do
not, since each such vertex is named and divides the line's names. The same cut of
one rod of height 4 has two vertices fewer and one set of names. Main
`d0bc007e210` does the same on this scene. Measured on PR 11252, where ten such
cuts have names by the order (`ord13.py` there: two and three rods, two and three
prisms).

## Why

The first tool's step divides its line at the rim, since the line's two edges end
there. The last step glues the rim away, and nothing joins the line's pieces at
the vertex that is left. For the last tool the rim goes in the same step.

## Done when

A vertex where two edges between the same two faces run on along one line, and
which no member had, does not stand in a finished body, and the scene above has
one set of names in both orders.
