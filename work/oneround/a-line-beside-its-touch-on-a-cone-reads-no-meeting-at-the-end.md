---
id: a-line-beside-its-touch-on-a-cone-reads-no-meeting-at-the-end
kind: issue
title: A line touching a cone beside a span end that stands on it reads the touch inside and no meeting at that end: a cone has no run reading
status: closed
priority: P1
cost: M
opened: 2026-12-23
closed: 2026-12-24
pr: 10698
---

Found by the near-tangent-line lane, 2026-12-23, asking what a line's run reads on the surfaces its rule leaves out.

## The finding

C5's end rule makes a root the span end's meeting where the carrier runs from the root to that end on the surface. `curve_face::carrier_distance::run_reading` reads that run on a plane, a cylinder, a sphere and a torus. On a cone it answers `RunReading::Unread`, since `distance` has no cone arm, and the end rule then reads the root's chord to the end alone (`curve_face/cross.rs`, `place_by_runs`). So a touch a few millimetres from an end that stands on the cone reads `Inside`, and the end gets no meeting and no refusal.

**Measured** at `f64`, ε 1e-9, by a scratch probe through `curve_face::cross`: half-angles 0.2, 0.7 and 1.3 rad; a line touching the cone at slant 0.1, 1 and 10 m, at a slope of 1e-3, 1.75e-2, 0.1 and 0.7 off the ruling, in the tangent plane; one end 0.3 ε or 0.9 ε off the cone, the other 30 ε or 1000 ε. Of 168 such spans, 167 answer one meeting, `Inside`, where the touch is the near end's. One refuses, on the pose's `ConeLead` rung.

**Smallest case:** half-angle 0.7 rad, touch at slant 1 m, slope 0.0175 (1°), the span from 2.2 mm before the touch (0.9 ε off the cone) to 13 mm past it.

On a cylinder and a sphere the same spans answer the end's meeting (`curve_face::line_run_rows`). On a torus a line hugging the tube refuses at the root search. PR 9793's reading of what each end is owed skips a surface with no distance, so it does not reach this.

It is a reading's answer. No body is known whose result it moves: a touch that a curved face holds refuses in the Boolean with no declared cover.

## What closed it

`carrier_distance::ConvexLine` has a cone arm (`ConeLine`), so every reader of a line's run reads a cone. From one nappe the elevation is convex along a line: greatest at an end, least at one point in closed form. A run across the plane through the apex is split where the line crosses it.

**Nothing is refused for standing at the apex.** The sides of that split are read without asking which nappe either is on, since the line leaves the plane at its own rate both ways.

**It moves Booleans, against what is said above.** An end joined to its crossing by a run is read through the face's boundary along that run (`topo::boolean::face_reading::joined_on_face`), and that reading had no foot and no reach on a cone, so it refused wherever a joined end now stood. `carrier_distance::foot` and `carrier_distance::reach_over` give it both, the reach being read over the run, since a cone's shrinks to nothing at its apex. A run whose boundary meeting lies between the root and the end refuses, as on every other surface: `work/splice/a-joined-runs-boundary-meeting-is-not-read-as-its-event.md`.

A conic's or a spline's run on a cone was unread then; it is read since `a-conics-run-on-a-cone-is-read-by-its-chord-alone` closed (2026-12-26).
