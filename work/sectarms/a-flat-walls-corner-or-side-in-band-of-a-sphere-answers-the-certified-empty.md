---
id: a-flat-walls-corner-or-side-in-band-of-a-sphere-answers-the-certified-empty
kind: issue
title: a flat NURBS wall whose corner, or a point inside one of its sides, is the nearest point to a sphere within the escalation band answers the certified empty
status: open
opened: 2026-12-15
priority: P1
---


Found by PR 9281's delta re-review (probe rows, not committed).

## What happens

The bilinear flat wall `z = 0` over the unit square, against a sphere
whose nearest point on the wall is a corner, or a point inside one of
its sides, at a gap of 0.05 to 0.95 of the band's escalation:

- the corner pose: the sphere centred at `(−0.3, −0.3, 0.5)` with
  radius `√0.43 − gap`;
- the side pose: centred at `(0.5, −0.3, 0.5)` with radius
  `√0.34 − gap`.

At every such gap the regularity sweep reads `LoopFree([])` and the pose
answers `Ok(Counted([]))`, the certified empty. At `−0.5` of the
escalation (the sphere through the wall) the same poses answer a
`Reaching` component, so the reading decides sharply inside the band.
The behaviour is the same on main `fbe59ffdf6`.

## Why it matters

`crates/geom-brep/README.md:975-983` says the boundary pass decides
each side and that anything in band escalates. A pose within the band
at a side or a corner is a near touch there, and the certified empty
tells the boolean that the faces are apart
(`crates/topo/src/boolean/section_cert.rs:1551`).

The in-band rule of PR 9281 does not reach it. That rule reads the
sweep's own declines (`crates/geom-brep/src/pair_section/spline_implicit.rs:876`,
`never_empty_in_band`; `curved.rs:132`). Here the sweep does not
decline: every cell near the corner is regular or excluded, and its
loop-free verdict (`curved.rs:150`) stands. The boundary pass reads no
graze at the side.

## Next

Find where the boundary pass reads a side's nearest approach to the
partner, and make an approach within the band escalate rather than read
clear. Pin both poses at 0.5 of the escalation: not `Ok(Counted([]))`.
