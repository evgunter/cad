---
id: a-conics-run-on-a-cone-is-read-by-its-chord-alone
kind: issue
title: A conic's run on a cone is unread, so a root beside a span end that stands on the cone is placed by its chord alone
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## The finding

`curve_face::carrier_distance::run_reading` reads a line's run on a cone (`ConvexLine`), and a circle's, an ellipse's or a spline's answers `RunReading::Unread`: the walk of pieces needs a length that the distance's bend is bounded by (`reach`), and a cone has none that holds everywhere, since its bend grows without bound toward the apex. The end rule then reads the root's chord to the end (`curve_face/cross.rs`, `place_by_runs`). So a conic that touches a cone beside a span end standing on it can read the touch `Inside`, and the end gets no meeting. `run_on` answers `false` on every such run, a circle of latitude included.

**Read in the code, not measured.** The line's case was the same and read `Inside` on 167 of 168 spans before it had a closed form.

## What would close it

`between` already walks a conic's run on a cone, with a reach taken from the run's own least distance to the axis (`cone_reach`). `run_reading` and `run_on` can take the same reach where it is a length, and stay unread where the run nears the apex. A conic's distance is not convex, so the line's closed form does not carry over.
