---
id: a-thread-cannot-be-authored
kind: issue
title: no threads: a threaded rod or hole cannot be written
status: dispatched
opened: 2026-12-23
priority: P0
cost: X
points: 20
refs: [a-square-wire-spring-whose-wire-keeps-a-face-to-its-axis-cannot-be-written, the-klein-loop-sweep-has-no-document-spelling]
---

There is no thread or helix verb, and no document or Python spelling of a
helical sweep. The library can carry a section along a helix: the tour's
project box has a six-turn round spring
(`demos/tour/src/projectbox.rs`, `coil` / `spring`).

**What can be done today**, by hand at the library door (the thread
probe, 2026-12-23; the program's log has the numbers): a V section lofted
through planes that hold the axis cuts a rod, taps a hole and raises a
ridge, with right volumes. It takes minutes for three turns and over an
hour for ten. A groove open at both ends of a rod has not been built. A
path sweep's section turns 19° a turn against the axis at M6 proportions.

## What it takes

- **The section must hold its angle to the axis.** Every sweep carries
  the rotation-minimizing frame, which rolls against a helix's axis, so a
  V-thread's flanks would turn as it climbs. This is
  `a-square-wire-spring-whose-wire-keeps-a-face-to-its-axis-cannot-be-written`
  (LOFTMATCH).
- **A helix in the document**: `the-klein-loop-sweep-has-no-document-spelling`
  (PYDOOR).
- **The cut**: a helical spline face against the coaxial cylinder it is
  cut into, for many turns, and how the thread runs out at each end.
- **What a person writes**: a standard size (M6 × 1), or pitch, depth and
  profile. And whether a thread may be cosmetic, carried as a note and
  not as geometry, which is what most CAD tools do by default.

## Done when

An M6 × 1 rod and its tapped hole can be written in one call each, build,
and export.

## Cost

20 points: the design, with the cosmetic question first since it may
defer the rest (4), the held frame and the helix path if their rows have
not landed (8), and the cut with its run-outs and cost (8).

## The design, and its units (2026-12-24)

Designed in `crates/sweep/README.md` `[sweep.screw]` (PR 10203). Whether a
thread may be written without its geometry is left open
(`a-thread-may-be-written-without-its-geometry`), and holds none of these up.
In order: `a-section-sweeps-along-a-screw`,
`a-screw-wall-cut-square-keeps-its-screw`,
`a-document-and-python-sweep-along-a-screw` and
`a-thread-is-written-by-its-standard-size` make the job possible. After
them come the mouth, the clearance, the ray and the mesh.
