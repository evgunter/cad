---
id: a-blends-band-is-fitted-and-certified
kind: issue
title: The band of a blend with no closed form: its description, the fit, and the certificate against the two supports
status: closed
closed: 2026-12-28
pr: 10442
opened: 2026-12-24
priority: P0
cost: H
parent: a-fillet-along-two-crossing-cylinders-refuses
branch: canal/band-fit
---


The first unit of `a-fillet-along-two-crossing-cylinders-refuses`. What it
builds is decided: `crates/sweep/README.md` ("What a blend means"),
`crates/geom-brep/README.md` (C7, C8, O2, O3), and `work/canal/log.md`,
2026-12-24, for the means.

- A second `SurfaceDescription` beside `Offset`: the two supports by
  value, the side of each, the length, ball or chamfer, and a witness for
  the branch. Every reader of the enum answers for it.
- The fit, for a ball and for a chamfer, over an open or a closed stretch
  of the edge. A closed one joins **smoothly by construction**: the survey
  found that an offset fit closes with a kink that tier 3 refuses
  (`SliverDihedral`, 1.0e-6 to 1.8e-6 at ε 1e-6), however good it is in
  position. The seam's row is stored outright.
- The certificate, in its five parts, with the foot limb.
- The slot's certifying, carrying and mapping arms.

It takes the supports and the branch as given. Whether the blend exists is
`a-blends-validity-is-read-over-its-growth`.

## Done when

The bands of both witnesses, fillet and chamfer, fit and certify at every
ε the suite runs at `f64`, in seconds. A fit moved past ε, on the wrong
side, on the wrong branch, or slipped along its support by more than ε,
does not certify.

## Closed

PR 10442, between planes, cylinders and spheres. PR 12072 adds a cone and a
ring torus.
