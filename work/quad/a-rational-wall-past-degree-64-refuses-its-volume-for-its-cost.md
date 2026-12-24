---
id: a-rational-wall-past-degree-64-refuses-its-volume-for-its-cost
kind: issue
title: A rational spline wall of degree above 64 refuses its volume, because reading it takes too long
status: open
opened: 2026-12-24
priority: P3
cost: L
---


Filed by LATHE's `lathe/quotient-degree` (PR 10431), which let the lane read
every degree and then stopped it at 64 for the time that it takes.

## What

`MeasureCells::build` (`crates/geom-brep/src/props/quad/cells.rs`) refuses a
rational patch with a direction of degree above 64, `WallDegreeCostly`, and
`patch_bound`'s quotient statement refuses the same (`DegreeCostly`). No bound
fails there. The flux's second partials stand over `W⁵`, so a hull is a
Bernstein row of `5p`, cut by de Casteljau at `(5p)²` per line, on every block
of every round.

**Measured** (release, 4 vCPUs shared by three runs): `import_step` of a solid
2 m tall with one elliptic wall `(p, 1)`.

| degree | 11 | 25 | 29 | 57 | 64 | 100 | 200 |
|---|---|---|---|---|---|---|---|
| now, s | 0.28 | 1.0 | 1.3 | 2.8 | 3.3 | refused, 0.47 | refused, 1.5 |
| with no stop, s | | | 1.4 | 4.7 | | 17 | 71 |

The degree-100 and degree-200 solids imported when nothing stopped them.

## What it asks

A hull whose cost is the degree's own, as `props::rational_rim`'s Bernstein
rows are read (one sum a row at a piece's middle, and a hull for the rest).
Nobody has met a wall of such a degree.

## Done when

The degree-200 solid imports in about the time that the degree-25 one takes.
