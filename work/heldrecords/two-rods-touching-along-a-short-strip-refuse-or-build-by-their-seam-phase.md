---
id: two-rods-touching-along-a-short-strip-refuse-or-build-by-their-seam-phase
kind: issue
title: Two rods touching along a 3e-5 strip refuse TangentSide in band at one seam phase and build at another
status: closed
opened: 2026-12-15
priority: P1
closed: 2026-12-20
---


Found by the FULL review of PR 9314 (`heldrecords/at-rest-table-reach`,
MINOR-2, 2026-12-15), and re-read on that PR's transverse-lever head.

## What

Two rods of radius 0.5, about (0, 2.5) and (1, 2.5), touch externally
along the ruling at (0.5, 2.5). The second is `h` tall. Each is
`LoopProgram::circle_split(cx, 2.5, 0.5, 2, phase)` extruded, so its
seams sit at `phase` and `phase + π`. Their union (editor-core
`union_over`) at the default ε on PR 9314's shared-run head, where the
table's second order is levered at how far both faces run off the ruling
(`geom_brep::shared_run`):

| h | phase a, phase b | outcome |
|---|---|---|
| 1 | 0, 0; 0, π/2; π/2, π/2 | builds, `Bar::Tier3Prime` |
| 3e-5 | 0, 0 | refuses `Escalated(Coincidence(TangentSide, Spent(Tangent)))`, `tangent_sector_order2` 1.8e-9 |
| 3e-5 | 0, π/2 | refuses the same, 1.8e-9 |
| 3e-5 | π/2, 0 | builds, no face–face record, `Bar::Tier3Prime` |
| 3e-5 | π/2, π/2; 0.3, 0.3; 1e-3, 1e-3 | builds, one face–face record, `Bar::Tier3Prime` |

The pose is one exact external tangency, and it is legal: it builds at
other phases. So the verdict at h = 3e-5 follows where the profiles'
seams sit.

- At (0, 0) every half-wall of either rod ends on the ruling. The
  half-walls on opposite sides of it meet only on the line: their shared
  run is Zero, so no second order is read, and the pair holds its
  tangency on the first order. The glue door's table no longer refuses
  any phase. At h = 1 the union builds at every phase. Pinned:
  editor-core
  `union_fold_face_face_touch::two_rods_touching_along_a_ruling_build_at_every_seam_phase`.
- At h = 3e-5, (0, 0) and (0, π/2) refuse at the sector side reading. The
  margin 1.8e-9 is κ_rel·h²/2 at κ_rel = 4 and h = 3e-5: the second order
  levered at the strip's length along the ruling, where the walls do not
  part (`Coincide::TangentSide`, `boolean/sectors.rs` `tangent_lump` →
  `tangent_relative_side`, levered at each bound's own reach). That is
  `the-tangent-lump-levers-its-second-order-at-a-bounds-own-reach`, whose
  fix is the same shared-run reading.

## Owed

Lever the sector lump's second order at the faces' shared run
(`the-tangent-lump-levers-its-second-order-at-a-bounds-own-reach`). Then
pin the h = 3e-5 phases (0, 0) and (0, π/2) building as the others do,
and measure.

## 2026-12-18 — every phase builds (`heldrecords/tangent-lump-shared-run`)

With the sector readings levered at the shared run
(`the-tangent-lump-levers-its-second-order-at-a-bounds-own-reach`),
the h = 3e-5 rods build at (0, 0), (0, π/2), (π/2, 0) and (π/2, π/2),
as at h = 1, each two solids of volume π/4·(1 + h), confirmed at
`Bar::Tier3Prime`. Face–face records: one at (π/2, π/2), at either
height, and none where a rod's seam lies on the ruling.

Two readers refused, one after the other once the first was levered.
At (0, 0) and (0, π/2) the coincident-record descent (`recl.rs`,
`recl_sectors`) read the short rod's top-corner bisector, 3e-5 long; the
pair's run is a quarter turn of either wall. Then the line cone's
membership read a divider's section (A's z = 3e-5 circle, 3e-5 of arc)
against the opposite half-wall of B, whose run with A's is Zero: no
touch's second order is read there, so its departure, in band, holds
the bound's first-order reading rather than refusing. At (0, π/2) the edge–sector flank keys read the
same section through `side_read`.

Pinned: editor-core
`union_fold_face_face_touch::two_rods_touching_along_a_ruling_build_at_every_seam_phase`,
at every ε row. At 1e-6 the (0, 0) pose, which refused
`ClassificationInvariant`, builds as well
(`a-short-rod-touching-along-a-ruling-refuses-classification-invariant-at-1e-6`).
