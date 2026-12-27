---
id: a-lines-run-on-a-spheroid-is-read-by-its-chord-alone
kind: issue
title: A line's run on a spheroid is unread, so a root beside a span end that stands on the spheroid is placed by its chord alone
status: open
opened: 2026-12-27
priority: P2
cost: M
---


## The finding

`curve_face::carrier_distance::run_reading`
(`crates/geom-brep/src/curve_face/carrier_distance.rs`) reads a line's run
on a cylinder, a sphere and a cone in closed form (`ConvexLine`), and on a
spheroid answers `RunReading::Unread`. The end rule then reads the root's
chord to the end (`curve_face/cross.rs`, `place_by_runs`). So a line that
crosses a spheroid at a shallow angle, close by a span end that is within
the band of it, can have its root read `Inside`, and the end gets no
meeting. A box's edge is such a span.

**Read in the code, not measured.** The cone's line was the same, and read
`Inside` on 167 of 168 spans before it had a closed form.

## What would close it

A spheroid is convex, so a line's signed distance from it is convex along
the line, which is what `ConvexLine` rests on: greatest at an end of the
run, least at one point. The distance itself is a quartic's root, but the
run needs only a bound on each side, and both are written:
`geom_brep::spheroid_distance_above` shows a point on, and
`geom::cover::off_spheroid` shows one off. The two part by a thirtieth of
the distance near the surface. A curved span's run has no such form, and is
`a-plane-cut-aslant-on-a-spheroid-builds-with-its-ellipse-rim`'s.
