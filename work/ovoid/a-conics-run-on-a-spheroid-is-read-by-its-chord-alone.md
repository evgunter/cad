---
id: a-conics-run-on-a-spheroid-is-read-by-its-chord-alone
kind: issue
title: A conic's run on a spheroid is unread, so a root beside a span end that stands on the spheroid is placed by its chord alone
status: open
opened: 2026-12-27
priority: P2
cost: M
---


## The finding

`curve_face::carrier_distance::run_reading`
(`crates/geom-brep/src/curve_face/carrier_distance.rs`) walks a circle's or
an ellipse's run piece by piece, and each piece needs the surface's distance
and its reach. A spheroid has neither written (`distance`, `reach`), so the
run answers `RunReading::Unread`. The end rule then reads the root's chord to
the end (`curve_face/cross.rs`, `place_by_runs`). So a conic that crosses or
touches a spheroid at a shallow angle, close by a span end that is within the
band of it, can have its root read `Inside`, and the end gets no meeting.

**Read in the code, not measured**, as the line's
(`a-lines-run-on-a-spheroid-is-read-by-its-chord-alone`) and a cone's
(`work/oneround/a-conics-run-on-a-cone-is-read-by-its-chord-alone.md`).

## What would close it

The walk needs a bound on each side and not the distance: the image's form
(`implicit::conic_spheroid_form`) over a piece is at most the distance, and
over the ratio of the radii at least it, so both are in closed form along a
conic. Where the ratio is wide the upper one is loose, and
`geom::cover::to_spheroid` is the finer.
