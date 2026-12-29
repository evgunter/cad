---
id: a-spline-wall-with-a-pole-at-each-end-panics-the-mesher-on-a-partial-turn
kind: issue
title: Meshing a 270-degree egg whose side is one spline wall panics, an identified-vertex fan edge used four times
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Measured on `splinewall/ovoid-probe` (`613f38050d`, not for merge; the probe is
`crates/step-import/tests/ovoid_probe.rs`), release, ε 1e-9.

An egg (a spline meridian with both ends on the axis) turned 270 degrees, its
side one spline wall collapsed to a point at each end, rests, measures inside
its target and goes out and back through STEP. `mesh::tessellate` panics on it
at a debug assertion in `crates/mesh/src/trimmed.rs`: "identified-vertex fan edge … used 4 times
in one trimmed patch; the duplicate-id drop left something other than a fan".

It panics where the wall goes round as a quartic in even spans and as a cubic.
Two quintics, of one span and with three inner knots, mesh. A full egg in the
quartic meshes too, with the kernel patched so that it rests. The cause is not
traced.

**P1:** a revolved spline is to mint such a wall in the quartic
(`the-revolve-mints-the-exact-nurbs-wall-where-no-kind-fits`), and
`the-egg-and-the-elliptic-prism-meet-the-bar` waits on it. A STEP file can
bring one in today.

## Done when

The wedge meshes within its chordal bound, closed, in every net that it can be
written in, and is a row.
