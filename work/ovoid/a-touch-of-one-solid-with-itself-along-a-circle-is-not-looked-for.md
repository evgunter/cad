---
id: a-touch-of-one-solid-with-itself-along-a-circle-is-not-looked-for
kind: issue
title: The census of one solid looks for touches along lines only: a curved face that touches another of its solid along a circle, or at an undeclared point, passes as clean
status: open
opened: 2026-12-26
priority: P2
---

Tier 3's census finds, on its own, one touch of a solid with itself between
two curved faces: along the closed-form tangent line of a plane and a
cylinder, or of two cylinders (`sweep_same_solid_tangent_lines`,
`crates/topo/src/census.rs:11570`, whose candidates are
`geom_brep::tangent_locus_kinds`, `crates/geom-brep/src/locus.rs:187`). The
module doc says so ("Genuinely undetected until C9/C6",
`crates/topo/src/census.rs:95`), and no row on the tracker does.

So a face that touches another of its own solid goes unseen where

- the touch is a circle: a ball, a spheroid or a cone seated in a coaxial
  cone or a torus of the same solid, with material between them elsewhere;
- the touch is one point inside both faces: a ball or a spheroid on a plate
  of its own solid. The point pass (`sweep_self_touch_points`) reads a point
  that a record, a standing finding or a shared vertex names, and nothing
  names this one.

The body passes tier 3 with no finding. It holds for every curved kind but
the cylinder, so it is not the spheroid's own.

**Read and not run.** Check first: build a plate with a dome over it, bridged
into one solid, the dome's pole touching the plate, and ask
`validate_geometric`. The injectivity engine (`topo::clearance::embedded`)
reads such a pair and should see the touch, so a caller that asks it is not
misled, and it may be the reading to use here.
