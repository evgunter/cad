---
id: two-spline-walls-a-hair-off-smooth-at-a-rim-refuse-at-the-sector-side
kind: issue
title: Two spline walls a hair off smooth at a shared rim refuse at the sector side over five decades of angle, where planes refuse over one
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by the lane on stacked lofts (SECTARMS), sweeping the angle of
their rim.

## What

Two square lofts stacked on one rim: half-widths 1, 1.2, 1 under
1, 0.8 + d, 1. The two walls at each rim edge differ in slope by `4d`, and
`d = 0` is exactly smooth. Unions, with the smooth seam and the polish
cured and PR 10458's loop guard, so that nothing else stops them:

| d at ε 1e-9 | union |
|---|---|
| 0 to ±1e-10 | builds |
| ±3e-10 | `Escalated{SeamWedge}`, the band |
| ±6e-10, ±1e-9, ±3e-9 | `Escalated{Coincidence(SectorSide)}` |
| ±1e-8, ±3e-8, ±1e-7, ±1e-6, 1e-5 | `CurvedSectorSideUnsupported`, verdict `Zero` |
| ±1e-4 | `Escalated{PierceCurvature}` |
| 2e-4, 3e-4, 5e-4, ±1e-3, ±1e-2 | builds |

At 1e-6: 1e-7 builds, 3e-7 is the band, 1e-6 to 3e-3 stop as above,
±1e-2 and 3e-2 build.

**Planes refuse over one decade.** Two trapezoid prisms whose side slopes
differ by `d`, on the same build:

| ε | builds | refuses |
|---|---|---|
| 1e-9 | 0 to 1e-10, merged; 3e-8 to 1e-2 | 1e-9 in the merge; 3e-9, ±1e-8 at `VertexOnFace` |
| 1e-6 | 1e-3 | 1e-6 in the merge; 1e-5 at `VertexOnFace` |

So the angle is decided well before the spline walls' reading of it is.

## Why it matters

Dimensions rounded to a few digits put slopes 1e-5 apart where the drawing
says smooth. Such a joint refuses, and a flatter or a sharper one builds.

## Cause (traced)

A bound's side of a face is asked of its departure
(`boolean/sectors.rs`, `side_read`), and no departure reads against a
spline face. The side then falls to `charged_read`: the bound's tangent
against the face's tangent plane, charged for the most the face could bend
back, whichever way it bends (`bound_side.rs`, `read`). At a slope `s` to
the plane the charge leaves `s²·lever/4`, which has to clear the band, so
the slope has to pass about `2·√(band/lever)`. A tie the charge makes is
refused as it stands (`charge_tie`). A plane's lever is infinite, its
charge nothing, and its slope is read at the band.

The refusals' margins are `0.522·d²` over 1e-8 to 1e-5. At ε 1e-9 that
reaches the band's zero at `d = 4.4e-5` and its escalation at 1.4e-4, where
the table turns from `Zero` to the escalation and from that to a body. The
three rows at ±6e-10 to ±3e-9 are the first order's own gap, as a plane has.

## What would answer it

The charge assumes the worst bend because nothing reads the bound against
the spline face past its tangent. The bound here is an edge with a curve,
and both leave one rim: a reading of how the edge parts from the face over
a stretch (what a departure is at the other faces) would say the side at
the slope the band reads, and refuse where the two bend back together.

## Measured again 2026-12-29

With the smooth seam described as the walls' shared row, and nothing stepped
past, on main at `ff38149a6ea`. `d` as above, in units of ε, both signs and
both orders alike:

| ε | builds | `SeamWedge` | `SectorSide` | `PierceCurvature` | builds from |
|---|---|---|---|---|---|
| 1e-6 | to 0.1 | 0.3 | 0.5 to 3 | 10 to 1000 (1e-5 to 1e-3) | 1e-2 |
| 1e-9 | to 0.1 | 0.3 | 0.5 to 3 | 10 to 1e5 (1e-8 to 1e-4) | 1e-3 |
| 1.37e-12 | to 0.1 | 0.3 | 0.5 to 3 | 10 to 1e4 (1.4e-11 to 1.4e-8) | 1e-5 |

The long stretch refuses `Escalated { PierceCurvature }` where it was
`CurvedSectorSideUnsupported`; what changed that is not traced. Planes at the
same angles merge up to 0.3 ε, refuse from 0.5 to 3 ε, and build from 10 ε up.
The band's own refusal at 0.3 ε is a row
(`a_rim_in_the_band_refuses_between_spline_walls_and_merges_between_planes`).
