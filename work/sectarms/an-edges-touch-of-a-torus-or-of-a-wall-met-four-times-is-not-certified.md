---
id: an-edges-touch-of-a-torus-or-of-a-wall-met-four-times-is-not-certified
kind: issue
title: An edge that touches a torus, or a round edge that touches a cylinder it could meet four times, refuses: its roots are searched, and a double root among them is not certified
status: open
opened: 2026-12-30
priority: P1
cost: M
---

## What a user meets

A block whose corner edge touches a donut, or a round hole that touches a ball's own seam: every
operation refuses, where the same block builds on a rod, a cone or a ball. P1: the poses are plain ones
on round numbers, and `crates/topo/README.md` (the one-sided cover) discloses the gap.

## Measured

`f64`, ε 1e-9, 1e-6 and 1.37e-12 alike.

| Edge | Wall | Answer |
|---|---|---|
| a block's straight corner edge | a torus of radii 0.4 and 0.1, at its outer equator | `CurvedPierceUnsupported`, all six operations (`an_edge_that_touches_a_torus_or_a_spline_wall_refuses`, `crates/sweep/tests/an_edge_touching_a_curved_wall_is_cut_there.rs`) |
| a ball's seam circle | a drill's cylinder, square to the seam's plane's normal | `CurvedPierceEscalated`, `ArcCylinderRoots` (`work/sectarms/a-hole-that-just-touches-a-balls-seam-or-the-cuts-meridian-refuses.md`) |

## Why

An edge is cut at a touch (`reduce::span_verdict`, `SpanVerdict::Touch`) where the crossing layer answers
one (`geom_brep::curve_face`, `MeetingKind::Touch`). It answers one for a line with a cylinder, a cone or a
sphere, and for a circle or an ellipse whose gap to the wall has one harmonic. The other pairs' roots are
searched for on the carrier, and a double root leaves the search with a piece it cannot settle.
`geom_brep::half_angle::certified_subdivision_touching` certifies such a touch on a charged jet, and no edge
reading asks it.

A spline wall's touch is `work/sectarms/an-edge-that-touches-a-spline-face-or-a-spline-edge-that-touches-a-plane-refuses.md`.

## Done when

The torus row of the table builds in every operation at its volume, and the seam's row closes its own.
