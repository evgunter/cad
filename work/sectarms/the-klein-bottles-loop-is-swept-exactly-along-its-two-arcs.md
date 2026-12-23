---
id: the-klein-bottles-loop-is-swept-exactly-along-its-two-arcs
kind: unit
title: The Klein bottle's loop is swept exactly along its two arcs, by path_sweep, and not fitted through 13 stations
status: open
opened: 2026-12-23
priority: P1
cost: M
---

Ev, 2026-12-23, on PR 10012: "it seems like the way the klein bottle is
lofted is pretty busted and should probably be rethought".

The loop's spine is two arcs in one plane (270° and 90°, radius 1.2 m).
`demos/tour/src/klein.rs` sweeps the annulus along it by `sweep_body`, a fit
through 13 stations, which leaves the neck 1.24° off and strays from the
spine by up to about 18 mm
(`work/lathe/a-fitted-sweep-strays-from-its-path-and-says-nothing.md`).
`sweep::path_sweep` (PR 8475, after the scene was written) sweeps a planar
chain of lines and arcs exactly, into pieces of torus.

## Done when

- The scene's loop is built by `path_sweep`. It is tangent to the neck all
  the way round the rim, and its volume is Pappus's to rounding.
- Walls 3 and 4 (the two joins) are measured on it at the three ε. Each
  builds, or is pinned at its honest stop with a tracker row for it.
- The lofted loop stays as a test fixture where it guards something: a
  spline wall that is tangent to a cylinder's rim at a point, and touches
  its surface again past the face (PRs 10021 and 10060).
- The scene's findings say what is true now.
