---
id: no-row-reads-the-reach-margins-tilt
kind: issue
title: No row reads solid_contain::reach_margin's tilt: deleting it passes every topo row
status: open
opened: 2026-12-11
---


Found by ONEROUND's U1 (`oneround/pads-deleted`, 2026-12-11), planting
the mutant for the term it kept beside a deleted pad.

`crates/topo/src/solid_contain.rs`, `reach_margin` (line 4071 at the
unit's base): the incidence the ray's rise is metered at is
`|d·n|/|n| + tilt`, `tilt` the carrier's residual at the root's point
over the least radius of curvature (`geom_brep::min_radius_of_curvature`),
which charges the root's point lying off the carrier. With `tilt`
multiplied by zero, all 5,001 rows of topo's `ci` profile pass. The
term is the only account of a root read off its carrier in
`reaches_root_in_band`, so a regression that drops it would land
unseen.

Owed: a row whose root's point stands off the carrier by more than the
band over the lever (a root solved on a stated carrier whose residual
at the solved point is not negligible, beside a met edge), where the
reach reads definite only with the tilt counted. Red against the tilt
dropped.
