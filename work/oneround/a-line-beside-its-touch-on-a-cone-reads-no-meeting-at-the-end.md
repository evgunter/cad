---
id: a-line-beside-its-touch-on-a-cone-reads-no-meeting-at-the-end
kind: issue
title: A line touching a cone beside a span end that stands on it reads the touch inside and no meeting at that end: a cone has no run reading
status: review
priority: P1
cost: M
opened: 2026-12-23
pr: 10698
---

Found by the near-tangent-line lane, 2026-12-23, asking what a line's run reads on the surfaces its rule leaves out.

## The finding

C5's end rule makes a root the span end's meeting where the carrier runs from the root to that end on the surface. `curve_face::carrier_distance::run_reading` reads that run on a plane, a cylinder, a sphere and a torus. On a cone it answers `RunReading::Unread`, since `distance` has no cone arm, and the end rule then reads the root's chord to the end alone (`curve_face/cross.rs`, `place_by_runs`). So a touch a few millimetres from an end that stands on the cone reads `Inside`, and the end gets no meeting and no refusal.

**Measured** at `f64`, ε 1e-9, by a scratch probe through `curve_face::cross`: half-angles 0.2, 0.7 and 1.3 rad; a line touching the cone at slant 0.1, 1 and 10 m, at a slope of 1e-3, 1.75e-2, 0.1 and 0.7 off the ruling, in the tangent plane; one end 0.3 ε or 0.9 ε off the cone, the other 30 ε or 1000 ε. Of 168 such spans, 167 answer one meeting, `Inside`, where the touch is the near end's. One refuses, on the pose's `ConeLead` rung.

**Smallest case:** half-angle 0.7 rad, touch at slant 1 m, slope 0.0175 (1°), the span from 2.2 mm before the touch (0.9 ε off the cone) to 13 mm past it.

On a cylinder and a sphere the same spans answer the end's meeting (`curve_face::line_run_rows`). On a torus a line hugging the tube refuses at the root search. PR 9793's reading of what each end is owed skips a surface with no distance, so it does not reach this.

It is a reading's answer. No body is known whose result it moves: a touch that a curved face holds refuses in the Boolean with no declared cover.

## What would close it

A cone's `implicit_residual` is its elevation, `ρ·cos α − z·sin α`. The distance `ρ` from the axis is convex along a line and the height `z` is affine, so the elevation is convex too on one nappe. The rule that reads a line's run on a cylinder and a sphere (`carrier_distance::ConvexLine`: the ends, and the run's least point) then holds here, given the line's least elevation over the run in closed form. `between` already reads a cone by `height` and `cone_reach`. A conic's run on a cone would need the walk of its pieces with that reach.
