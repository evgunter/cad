---
id: a-grown-chamfers-region-is-not-kept
kind: issue
title: A chamfer with no closed form has no region to read its reach in
status: parked
opened: 2026-12-24
priority: P0
cost: M
parent: a-chamfer-along-two-crossing-cylinders-refuses
blocked_on: [a-fillet-along-two-crossing-cylinders-refuses]
---

`Growth::region` (`crates/geom-brep/src/growth/region.rs`) is `None` for a
flat, so `grown_reach` refuses it. Two things are missing:

- the feet at the setbacks on the way. `growth/flat.rs` carries them and
  keeps only the last;
- the argument for what the region meets its supports in. A ball lies on
  one side of a support by its distance. The straight line between two
  feet may dip under a support that bulges toward it, and
  `Region::beyond`, which reads a wall seam against the trim, has no ball
  to stand on.

## Done when

The chamfer along the pipe tee's seam is read by `grown_reach`, clear at
the poses where the fillet's test has it clear.
