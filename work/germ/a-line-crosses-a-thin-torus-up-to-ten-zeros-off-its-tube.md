---
id: a-line-crosses-a-thin-torus-up-to-ten-zeros-off-its-tube
kind: issue
title: A line's roots on a thin torus stand up to 13 zeros off the tube, and are answered as solved with no reading of their height
status: open
opened: 2026-12-30
priority: P1
cost: M
---


Found by SPLICE's `splice/elbow-planar-crossing`, asked which of the curve × face
table's solved roots reach a caller with nobody having read their height.

## What

`cross` answers a line's meetings with a torus from the quartic's roots
(`line_torus_roots`, `crates/geom-brep/src/curve_face/line_quadric.rs`) as
`Place::Solved`. The storing door passes a solved root on as it is
(`Place::stored`, `store.rs`), so nothing reads how far it stands from the torus.

Lines square to the axis, or 1e-4, 3e-3 and 0.05 off that, through 6,000 thin tubes
(R 1 to 10, r 1e-3 to 0.1) from the crest down, each root's distance from the tube
read outside the kernel's arm:

| ε | roots answered | past the zero | past the escalation | farthest |
|---|---|---|---|---|
| 1e-6 | 42,862 | 62 | 4 | 12.8 zeros |
| 1e-9 | 117,205 | 0 | 0 | 0.02 |
| 1.37e-12 | 165,318 | 9,633 | 10 | 10.6 zeros |

The farthest: at 1e-6, R 1.158, r 9.788e-3, the line at x 0.404, climbing 1e-4 along
y, 1.084e-2 under the crest; at 1.37e-12, R 9.299, r 1.247e-3, x 2.856, climbing 0.05,
6.8e-10 under it. General lines meet it too: 6 of 32,152 at 1.37e-12.

Every other solved arm was drawn 20,000 times at each ε (a line and a conic against a
plane; a line against a cylinder, an elliptic cylinder, a cone, a sphere and a
spheroid; a circle against a sphere; every pose's touch), and none answered a point
past the zero. That is a draw and no proof. The searched arms are read where they are
stored.

**What a caller makes of it was not traced**: a vertex is minted at the root, on a
torus it is not in the zero of.

## A cure that serves

The spiric × plane door reads the same quartic, and moves such a root by a Newton
step along its oval, to one side of which the crossing is the only one
(`on_the_plane`, `spiric_plane.rs`). It lost no answer. A line has no such arc: what
keeps the step to its root is the quartic's own count and parting.

**One home for the reading, and not for the move.** `cross` places every solved root in
one place (`cross.rs`, where `Place::Solved` is made), and could read there how far its
point stands from the surface, for every arm. That would refuse what these two doors
leave off. The move needs what the arm knows, that no other root lies between. Alone,
the reading would refuse some 6 in 100 of the thin roots above at 1.37e-12.

## Done when

No root that the door answers stands past the zero from the torus on the draw above,
at the three ε, and none that it answers now is lost.
