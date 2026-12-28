---
id: a-lofts-corner-edge-does-not-certify-on-re-import
kind: issue
title: A loft's edge between two of its own spline walls does not certify when its STEP file comes back
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found by the STEP round-trip survey (2026-12-26): 2 of the 100 lofts of its
seeds 1 and 2 at ε 1e-9.

## What

A loft builds, is valid and exports. Import refuses the edge between two of its
own spline walls, `StepImportError::Adoption`, from the spline `Intersection`
lane:

- *the uniqueness tube's lower bound on the crossing angle lies inside the zero
  band … a sliver of the surface pair along the locus at this tolerance*
  (`loft`, seed 1, case 20);
- *the tube was not proved to hold one arc spanning the carrier at any rung*
  (`loft`, seed 2, case 11).

The native loft states such an edge as an iso of both walls and never proves
it by a tube. The file carries only the curve, so import reads the edge back as
a crossing and asks for the proof. Where the walls meet almost flat along the
edge, that proof has nothing to stand on, though the edge is a side of both
walls' own nets and could be read as one.

**Not established**: that these two edges are whole sides of both walls, which
is what the reading above needs. The probe prints each case:
`SURVEY_FAMILY=loft SURVEY_SEED=1 SURVEY_ONLY=20` on
`crates/step-import/tests/survey_round_trips.rs` at commit 12cff1c1a54, which stays in
the history of `importgate/survey-round-trips` and is not on main.
