---
id: two-rods-touching-along-a-short-strip-refuse-or-build-by-their-seam-phase
kind: issue
title: Two rods touching along a 3e-5 strip refuse TangentSide in band at one seam phase and build at another
status: open
opened: 2026-12-15
priority: P1
---


Found by the FULL review of PR 9314 (`heldrecords/at-rest-table-reach`,
MINOR-2, 2026-12-15), and re-read on that PR's transverse-lever head.

## What

Two rods of radius 0.5, about (0, 2.5) and (1, 2.5), touch externally
along the ruling at (0.5, 2.5). The second is `h` tall. Each is
`LoopProgram::circle_split(cx, 2.5, 0.5, 2, phase)` extruded, so its
seams sit at `phase` and `phase + π`. Their union (editor-core
`union_over`) at the default ε on PR 9314's head, where the table's
second order is levered at the reach of the region both faces occupy,
read from the ruling and capped by the meet's box:

| h | phase a, phase b | outcome |
|---|---|---|
| 1 | 0, 0 (both seams on the ruling) | refuses `Escalated(Coincidence(Contact))`, margin 0 |
| 3e-5 | 0, 0 | refuses `Escalated(Coincidence(Contact))`, margin 0 |
| 3e-5 | 0, π/2 | refuses `Escalated(Coincidence(TangentSide, Spent(Tangent)))`, 1.8e-9 |
| 3e-5 | π/2, 0 | builds, no face–face record, `Bar::Tier3Prime` |
| 3e-5 | π/2, π/2; 0.3, 0.3; 1e-3, 1e-3 | builds, one face–face record, `Bar::Tier3Prime` |

The pose is one exact external tangency, and it is legal: it builds at
other phases. So the verdict follows where the profiles' seams sit.

- At (0, 0), every half-wall of either rod ends on the ruling, so each
  face pair meets on that line and nowhere across it. The meet's reach
  across the locus is zero, the table's sagitta arm is zero, and the
  door refuses in band. That is what the faces' meet holds. It is pinned
  for both heights by editor-core
  `union_fold_face_face_touch::two_rods_whose_seams_lie_on_the_ruling_refuse_at_the_door`.
  At h = 1 this pose built before PR 9314, which levered the second
  order at the meet's diameter whatever the meet's width across the
  ruling.
- At (0, π/2), the margin 1.8e-9 is κ_rel·h²/2 at κ_rel = 4 and
  h = 3e-5, the second order levered at the strip's length along the
  ruling, where the walls do not part. It comes from the sector side
  reading (`Coincide::TangentSide`: the sector lumps of
  `boolean/sectors.rs` `tangent_lump` → `tangent_relative_side`,
  levered at each bound's own reach, filed as
  `the-tangent-lump-levers-its-second-order-at-a-bounds-own-reach`).

## Owed

- (0, π/2): trace which bound and lever read 1.8e-9. Lever it where
  both faces are, as the table now is. Pin the phase building as the
  others do, and measure.
- (0, 0): whether a pose whose faces meet only on the locus should still
  build turns on reading each face's own reach from the locus rather than
  their meet's. That is a design question (tier 3′'s consumed extent) and
  is not opened here.
