---
id: an-arcs-end-at-a-shallow-crossing-stops-short-of-where-the-end-check-looks
kind: issue
title: An arc between two spline walls refuses where it crosses a wall's side at a shallow angle: its end stops at a residual, not at a place
status: open
opened: 2026-12-26
priority: P1
cost: E
---

Two spline walls that cross cleanly can refuse `TubeNotOneArc` at 1e-9
where the section leaves a wall across its side at a shallow angle.

## What happens

- The settling of an arc's end stops when the residual is ε/100
  (`SSI_NEWTON_TOL`, `crates/geom-brep/src/ssi/march.rs`). Where the walls
  cross at the angle θ, a residual of ε/100 leaves the end up to
  (ε/100)/sin θ from the crossing.
- The end check looks for the crossing within ε/8 of the end (`end_reach`,
  `crates/geom-brep/src/ssi/four.rs`). So below about θ = 0.08 the end can
  be good by its residual and too far off to be found.
- The slice that is tried next does not save it. The end lies on the
  wall's side, and rounding puts the slice on the side or past it.

Measured on the carry rows' bulged wall (`y = 1.15 − 0.15·(z − 1)²`)
against a flat sheet leaning by 5e-4 along `x`, at height 1.145: the
residual is 7.5e-12, the end is 1.30e-10 m from the crossing, and the check
looks 1.25e-10 m around it.

## How often

A sweep of that pair, both orders, at 1e-9. None of 120 readings over
ordinary heights and leans refuses so, and 17 of 300 do near the bulge's
top, where the walls are nearly tangent. All read at 1e-6 and at 1.37e-12.

## The cure

An end is settled by how far it still moves, and not by its residual
alone: the step goes on until the last correction is within what the end
check looks in, so no new constant is needed. Where the walls run so nearly
alike that the correction does not shrink, the step count that is there
now ends it, and the pair refuses as it does today.

It is stop 5 of `two-crossing-lofts-refuse-every-boolean`.
