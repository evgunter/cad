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
along the ruling at (0.5, 2.5). The second is 3e-5 tall. Each is
`LoopProgram::circle_split(cx, 2.5, 0.5, 2, phase)` extruded; their
union (editor-core `union_over`), at the default ε, on the PR's head:

| phase a, phase b | outcome |
|---|---|
| 0, 0 (both seams on the ruling) | refuses `Escalated(Coincidence(TangentSide, Spent(Tangent)))`, 1.8e-9 |
| 0, π/2 | refuses the same, 1.8e-9 |
| π/2, 0 | builds, no face–face record, `Bar::Tier3Prime` |
| π/2, π/2; 0.3, 0.3; 1e-3, 1e-3 | builds, one face–face record, `Bar::Tier3Prime` |

The pose is one exact external tangency, and it is legal: it builds at
other phases. So the verdict follows where the profile's seam sits, which
no reading of the geometry should.

The margin 1.8e-9 is κ_rel·h²/2 at κ_rel = 4 (radii 0.5 and 0.5) and
h = 3e-5, the strip's length. It is the second order levered at the
strip's length along the ruling, where the two walls do not part.
Before PR 9314 the glue door's own table refused the (0, 0) phase the
same way, `Escalated(Coincidence(Contact))`. With the table levered
across the ruling (PR 9314), the door's table passes, and the refusal
comes from the sector side reading (`Coincide::TangentSide`, the sector
lumps of `boolean/sectors.rs` `tangent_lump` →
`tangent_relative_side`, levered at each bound's own reach). Where a
seam lies on the ruling, a bound of the sector at the strip's vertex
runs the 3e-5 seam edge.

## Owed

Trace which bound and lever read 1.8e-9, and whether
`tangent_relative_side`'s arm for a bound along the locus is that bound's
length or its reach across the locus. Then lever it across the locus as
the table now is, pin the (0, 0) and (0, π/2) phases building as the
others do, and measure.
