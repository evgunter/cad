---
id: a-fillet-along-two-crossing-cylinders-refuses
kind: issue
title: a pipe tee cannot be filleted: the edge where two crossing cylinders meet has no blend
status: dispatched
opened: 2026-12-23
priority: P0
cost: H
<<<<<<< HEAD
blocked_on: [a-blends-band-is-fitted-and-certified, a-blends-validity-is-read-over-its-growth, a-fitted-bands-contact-is-read-from-its-description, a-general-bands-reach-has-no-axis-to-be-read-in, a-fitted-faces-volume-takes-minutes]
branch: canal/carve
=======
blocked_on: [a-blends-band-is-fitted-and-certified, a-blends-validity-is-read-over-its-growth, a-fitted-bands-contact-is-read-from-its-description, a-general-bands-reach-has-no-axis-to-be-read-in]
>>>>>>> origin/main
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

## Decided

Ev, PR 10289: the band is the one that the edge grows into, stored as a
fit described by its supports and radius, and its smooth contact is read
from that description. The text is in `crates/sweep/README.md` ("What a
blend means") and `crates/geom-brep/README.md` (C7, C8, O2). The means
settled beside it are in `work/canal/log.md`, 2026-12-24.

## Done when

The witness fillets at every ε the suite runs, on both sides (the tee's
concave edge and a convex one), validates, meshes closed, and its volume
matches an independent quadrature.

## Cost

Cut into units on 2026-12-24, each its own row (`work/canal/plan.md`). What
is left here is the carve: the band put into the body, with its trims, feet
and seam taken from the fit, for one closed edge and for a loop cut into
several by the walls' seams, and the names.
