---
id: a-cut-a-little-past-a-lofts-touch-refuses-its-minted-edge
kind: issue
title: A box face a little past a loft's belly or waist refuses the section edge it mints, DescriptionUncertified
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by SECTARMS (2026-12-24) while driving cuts beside a touch.

## What

Lofts of three stations, v-degree 2, in common with a box whose face stands
a little past the place where it would only touch them: the square barrel
(half-widths 1, 1.4, 1) and the round one (those radii), the face `x = 1.4 − d`;
and the square waist (1.4, 1, 1.4), the face `x = 1 + d`. On PR 10531's
branch at 622595ae20c:

| ε | `d` | square barrel and waist | round barrel |
|---|---|---|---|
| 1e-6 | 30 ε, and 300 ε on | build | build |
| 1e-6 | 100 ε | `Escalated`, `SectorSide` in band | builds |
| 1e-9 | 30, 100, 300 ε | `DescriptionUncertified` | the same |
| 1e-9 | 1000 ε | `Escalated`, `SectorSide` in band | `DescriptionUncertified` |
| 1e-9 | 3000 ε on | build | build |
| 1.37e-12 | 30 to 3000 ε | `GermSectionUnbuilt`, the section's subdivision past 200,000 cells | not read |
| 1.37e-12 | 1e4 ε | barrel: `SectorSide` in band | not read |
| 1.37e-12 | 3e4 ε | barrel: `DescriptionUncertified`, escalated | not read |
| 1.37e-12 | 1e5 ε | barrel: `EdgeInFace { gap: SplineFace }` | not read |
| 1.37e-12 | 1e6 ε | barrel builds | not read |

At 1.37e-12 the waist was read at 30 and 100 ε alone, and at ε 1e-6 it also
refuses at `d` = 3e4 ε (0.03), `GermSectionUnbuilt`, for a foot point that
would not converge at t = 0.5.

The refusal is `Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted,
error: ResidualExceeded { check: EndpointStart } })))`, its margin 3.9e-6 m at
30 ε, 6.3e-7 at 100, 1.2e-7 at 300 and 2.0e-8 at 1000, the same on all three
lofts. So the minted edge starts off its vertex by an amount that falls as
the piece widens: the vertex is placed along an edge that is nearly level
there, and by a height read to within the band it can be off by about
`ε / sine`, for all that both stand on the box's plane. That is the likely
cause, and was not traced.

Nothing is answered wrongly. Every refusal is typed, and each body that
builds is EMPTY on the far side of the touch. The time is
`a-sliver-of-a-lofts-belly-takes-half-a-minute-to-refuse`: up to 114 s here
at ε 1e-9, and 162 s at 1.37e-12.

## At a corner edge (2026-12-29)

The loft of half diagonals 1, 1.4, 1 set corner-on, and a brick whose near face
is `d` ε inside its corner edge, x = 1.4 − d (the poses of
`crates/sweep/tests/a_corner_edge_touching_a_plane.rs`). All three operations,
both orders:

| `d` | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| 0.3 | the touch, built | the touch, built | the touch, built |
| 3 | `Escalated`, in the band | the same | the same |
| 30 | build, but the common part: `ResultInvalid`, `VolumeSignUnresolved` | `Join(BooleanJoin(Escalated))` | the same |
| 300 | build | `EdgeInFace { gap: SplineFace }` | the same |
| 1e4 | build | build | `EdgeInFace { gap: SplineFace }` |
| 1e6 | no pose | build | build |

`d` ε clear of the edge, every one of them from 30 on builds two bodies apart.
