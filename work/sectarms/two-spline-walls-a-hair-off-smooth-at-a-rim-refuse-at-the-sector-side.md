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

## Where

`EntersRead::Enters` (`geom_brep`), `BooleanError::CurvedSectorSideUnsupported`
and `topo`'s `BoundSideRead::SectorSideCurved`. The cause is not traced: the
refusals' margins at ±1e-8 to 1e-5 grow as the square of `d` (5.2e-17 at
1e-8, 5.2e-13 at 1e-6), which looks like a reading of the second order alone.
