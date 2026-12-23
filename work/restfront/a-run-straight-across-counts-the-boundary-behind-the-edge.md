---
id: a-run-straight-across-counts-the-boundary-behind-the-edge
kind: issue
title: The run straight across an edge counts the boundary on the far side of it, so a face that is a whole sphere but for a hairline slit reads as wide as the slit
status: open
opened: 2026-12-23
priority: P3
cost: M
---


## What is read

`Rim::run_across` (`crates/topo/src/section_run.rs`) bounds from below how
far a face goes off a station straight across an edge: the nearest point
where the face's boundary meets the plane across the edge there. It takes
the nearest on both sides of the edge, because the face's section always
gets that far whichever way it leaves. The other bound, the farthest point
of the face from the edge's carrier, is read off the boundary too.

A face that closes on itself and is cut by a hairline slit has all its
boundary beside the edge. The dimple of
`crates/sweep/tests/bool5r1_probes.rs`, a sphere of radius 0.1 revolved
through all but 6e-9 rad, is bounded by two meridians 6e-10 apart, so both
bounds read 6e-10. The face runs round the sphere. The wedge at each
meridian reads 6e-10 from below and past the band from above, and the
revolve refuses it `SliverRim`, undecided. The same solid with the slit
past the band builds.

## Why it is only P3

The refusal is typed and sound, and the slit itself is thinner than the
band. Main refused the same body at the finish (`VolumeUncomputable`).

## What would read it

The side of the edge the face lies on. A crossing behind the edge ends the
section only after the section has gone round the face, so its distance
from the station is no bound on how far the section got. A bound for that
case needs the greatest distance along the section, from the surface: for
a sphere or a cylinder, the far side of the section's circle.
