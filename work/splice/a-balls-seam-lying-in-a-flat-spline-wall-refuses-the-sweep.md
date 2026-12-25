---
id: a-balls-seam-lying-in-a-flat-spline-wall-refuses-the-sweep
kind: issue
title: A ball whose seam circle lies in a flat spline wall refuses SplineCrossingUnsettled, where the same ball turned about its axis is served
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `sectarms/a-loop-on-a-spline-chart` while turning a ball's pole
on its host's wall
([[a-marched-arc-ending-on-a-balls-pole-has-no-image-on-the-sphere-chart]]).

## What was measured

`sweep::test_support::loft_prism`, whose wall at `y = 1` is flat and is
stored as a spline, and a ball of radius 0.25 about `(0, 1, 1)`, at ε
1e-9, 1e-6 and 1e-12. Its pole turns about its centre:

| pole | result |
|---|---|
| `y`, square to the wall | builds, ∩ 0.0327249235 (half the ball) |
| `x`, in the wall | builds with that row's fix, at the same volume |
| `z`, in the wall | refuses `SplineCrossingUnsettled { operand: B, why: Floor }` in the sweep, on an edge of the ball against the wall |

## Why, read and not traced

`ball_poled` turns the ball's sketch onto its pole, and at pole `z` the two
seam meridians are in the plane `y = 1`: they lie in the wall along their
whole length. At pole `x` they are square to it. An edge on a spline face
is read by a walk that isolates meetings where its Jacobian is invertible
(`geom_brep::curve_face::spline_face`), and along an edge in the face it is
nowhere, so the walk ends at its floor.

A circle in a plane face is a coincidence the sweep serves. The nearest
row is a touch at one point,
[[an-edge-that-touches-a-spline-face-or-a-spline-edge-that-touches-a-plane-refuses]].

A row on a sibling branch may read the same way, not compared: an edge
through the end of a wall's chart where the face was cut away
(`an-edge-through-the-end-of-a-walls-chart-where-the-face-was-cut-away-refuses`).

A flat loft wall stored as a plane would not reach this arm
([[a-lofts-flat-wall-is-stored-as-a-spline]]), but a circle in a curved
spline wall would.

## Done when

The pole `z` pose builds at the volume above in all three operations and
both orders, or refuses with an error that names an edge lying in the
face; and a seam circle in a plane face answers as it does now.
