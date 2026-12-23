---
id: a-walls-side-or-corner-approach-in-band-that-the-sweep-reads-regular-answers-the-certified-empty
kind: issue
title: a NURBS wall whose side or corner is its nearest approach to the partner, within the escalation band, while the partner's form slopes across that side off zero, answers the certified empty
status: review
opened: 2026-12-15
priority: P1
branch: sectarms/side-approach-in-band
pr: 9800
---


Found by PR 9281's delta re-review (probe rows, not committed).

## What happens

The class: a wall whose nearest approach to the partner lies on one of
its sides, or at a corner, within the band, while `φ`'s slope across
that side is off zero. The sweep then reads every cell there regular
or excluded and answers `LoopFree([])`, and the pose answers the
certified empty. The wall's shape does not matter; flat and curved
walls both do it.

**Flat walls.** The bilinear flat wall `z = 0` over the unit square, against a sphere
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

**A curved wall.** The dome `z = −(x − ½)² − (y − ½)²` over the unit
square against a sphere whose nearest point on the dome is the side
point `(0.5, 0, −0.25)`, approached obliquely: centred at
`(0.5, −0.5, −0.15)` with radius `√0.26 − gap`, and also a sphere of
radius near 99 through the same point. At 0.5 of the band's zero, and
at 0.5 and 1 of the escalation, the sweep reads `LoopFree([])` and the
pose answers `Ok(Counted([]))` (PR 9281's focused re-review, at
`3e0b99e562`). Main answers the same empty at 0.05, 0.5 and 0.95 of
the escalation.

Not yet probed: a side that is a crease-free knot line shared with a
neighbouring face, and the plane lane against the oblique side.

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
clear. Pin the flat corner, the flat side and the dome's oblique side
at 0.5 of the escalation: not `Ok(Counted([]))`.
