---
id: a-lofts-corner-edge-does-not-certify-on-re-import
kind: issue
title: A loft's straight cap rim does not certify when its STEP file comes back
status: closed
opened: 2026-12-26
closed: 2026-12-27
pr: 11760
branch: importgate/two-bands
priority: P1
cost: M
---

Found by the STEP round-trip survey (2026-12-26): 2 of the 100 lofts of its
seeds 1 and 2 at ε 1e-9.

## What

A loft builds, is valid and exports. Import refuses one of the edges between
its **cap plane** and a spline wall, `StepImportError::Adoption`, from the
spline `Intersection` lane:

- *the uniqueness tube's lower bound on the crossing angle lies inside the zero
  band … a sliver of the surface pair along the locus at this tolerance*
  (`loft`, seed 1, case 20);
- *the tube was not proved to hold one arc spanning the carrier at any rung*
  (`loft`, seed 2, case 11).

The edge is a straight cap rim, and a whole side of its wall: its ends are the
corner controls of the wall's net, bit for bit. The net overshoots its sections
between two of them, so it narrows, and in the first case crosses itself, close
beside the rim.

The native loft states the rim by its closed form, in the cap's chart
(`sweep::swept::describe_face_rim_at_rest`), and never proves it by a tube.
Import read a cap's rim as the wall's own row (`build::cap_row`) where the row
was rational, and a curved polynomial row the same way (`level_iso`), but left
a straight polynomial one to the section. A section is a curve that had to be
found, so it owes the proof that nothing else of the pair runs beside it.

## Done when

A cap's rim is read as its wall's row before a section is asked for one, as
`[edges]` has it for a curve known in advance, and the two lofts come back.
