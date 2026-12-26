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

## The rim of a loft's cap refuses alike at ε 1e-6 (2026-12-26)

One of 13 lofts and sweeps with a flat-sided post through a wall, exported and
read back at ε 1e-6, refuses with *the tube was not proved to hold one arc
spanning the carrier at any rung*. The edge is the loft's own and the post
does not touch it: a straight rim between a cap plane and a wall of degree
(1, 2), whose two ends are the ends of the wall's side `v = 0`. So here the
edge is a whole side of its wall. The wall's side is
(-0.41076812, 0.28873846, -0.59555880) to (-0.65354432, 0.41697702, -0.67990642),
its next row (-0.41439008, 0.40312646, -0.53567574) to
(-0.59538463, 0.49873089, -0.59855860), its last (-0.34671484, 0.50390995,
-0.49911587) to (-0.56649092, 0.61999945, -0.57547257), and the cap's normal
(-0.32881425, -0.86770077, -0.37279559), in metres. **Not established**: whether
the loft refuses without the post, and whether this is the cause above.
