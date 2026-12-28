---
id: a-closed-edge-that-touches-a-hole-of-its-face-at-a-point-refuses
kind: issue
title: A cut whose closed edge touches a hole or a groove of its face at one point refuses, Euler where the point is the edge's own vertex and EdgeInFace Pocket elsewhere
status: open
opened: 2026-12-27
priority: P2
cost: M
---

**Found** by the comparison for a closed edge that divides a face with rings
(`a-closed-rider-in-a-face-with-rings-keeps-its-zero-area-ring`), on main and with that
cure alike. `f64`, default ε.

**The documents.** A plate `[0, 4]² × [0, 1]`, less a V-ring from below whose tip runs
round the circle of radius 1.2 about (2, 2) in the plate's top: the triangle over
(radius, height) (1.2, 1), (1.05, -0.5), (1.35, -0.5), revolved. Before it the plate
is bored by a square with one corner on the circle, at (3.2, 2):

| the square | the ring's seam at (3.2, 2) | its seam 0.7 rad on |
|---|---|---|
| inside the circle, to (2.6, 2) | `Euler(FanStartMismatch)` | `EdgeInFace { gap: Pocket }` |
| outside it, to (3.8, 2) | the same | the same |

Each in every order of the join's list. A V-groove in the ring's tool, whose tip runs
in the top from (2.45, 2) to (3.2, 2), refuses in the same two ways.

**Read, and not traced.** In `slit::part` an end of the edge that lies on another
vertex of the face's loops is joined to it. A closed edge has one vertex for both its
ends, and the vertex that it joins is on a ring and not on the outline: `Pocket` is that
refusal by name. `Euler` is an operator's own refusal handed on, where the two joins
of the one vertex meet, and says nothing to a reader: it wants a name at least.

**Done when** the four build, with the hole on its side of the circle and the two
solids that the ring leaves.
