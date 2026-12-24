---
id: a-fillet-along-two-crossing-cylinders-refuses
kind: issue
title: a pipe tee cannot be filleted: the edge where two crossing cylinders meet has no blend
status: open
opened: 2026-12-23
priority: P0
cost: X
points: 24
design: true
refs: [a-chamfer-along-two-crossing-cylinders-refuses, a-fillets-radius-cannot-vary-along-its-edge]
---

Measured on main `312541cf0e` through the Python door, release build, ε 1e-9.

## Witness

A rod of radius 10 mm and length 80 mm, united with a rod of radius 6 mm
and length 40 mm at right angles, then every edge filleted at 1 mm. The
union builds; the fillet refuses after 5.4 s:

> the fillet op refused at the seam edge of [the two side walls]: an
> edge's support pair has no analytic blend

The refusal is `BlendError::SpineUnsupported`
(`crates/sweep/src/blend/battery.rs`, `ARM_ROSTER`): the cylinder ×
cylinder arm is the parallel one only. No other spelling gets there, so a
filleted tee, manifold, handlebar or welded pipe joint cannot be made.

## What it takes

The ball's centre rides the intersection of the two offset cylinders,
which is neither a line nor a circle. The band is the envelope of the
ball along it: an approximating surface fitted under a certified bound,
as an offset of a spline surface already is. `docs/DRAFT-DESIGN.md` and
the shell's `Offset` fits are precedents for the certificate, and
`docs/KERNEL-VERBS.md` frontier (f) is the register's entry.

The same band serves an edge between any two supports whose ball rides
neither a line nor a circle. C8 and O2 (`crates/geom-brep/README.md`)
mark that gap *Not yet* and link here.

## To decide

What the band is at rest (a new fitted description beside `Offset`, or
an exact surface kind for a constant-radius canal), and what is certified
about its contact with each support. Weigh before building.

## Done when

The witness fillets at every ε the suite runs, on both sides (the tee's
concave edge and a convex one), validates, meshes closed, and its volume
matches an independent quadrature.

## Cost

24 points: the surface and its certificate (as a hard row, 8), the spine
as a marched offset section and the band's trims and pcurves on both
supports (8), and the volume, mesh and STEP doors reading the new face,
with the names (8).
