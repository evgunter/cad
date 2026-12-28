---
id: the-41-column-zigzag-wall-exhausts-the-chart-sweeps-cell-budget-at-a-one-metre-extent
kind: issue
title: ssi: the 41-column zigzag wall cut by y = 0 or y = 0.045 spends the chart sweep's 200 000-cell budget at a 1 m domain extent, though it certifies at 4 m
status: open
opened: 2026-12-14
priority: P3
cost: M
refs: [the-chart-sweeps-first-order-box-reads-its-derivative-off-the-whole-span-cell]
---

Split out of `the-chart-sweeps-first-order-box-reads-its-derivative-off-the-whole-span-cell`
when site 1 of `sectarms/enclosures-read-a-weaker-bound-where-a-stronger-one-exists`
landed (branch `sectarms/enclosure-rect-box`, 2026-12-14). That item
said: "Measure it on the cut box when this lands; if the budget still
binds, it is a row of its own." It still binds at one extent.

## What

The 41-column `zigzag_wall_of(41)` (`crates/geom-brep/tests/m5_pr7_ssi.rs`,
`fn zigzag_wall_of`: columns 0.05 m apart along `x`, alternating ±0.15 m
in `y`, cubic in `u`, extruded 0.8 m along `z`) cut by the vertical
planes `y = 0` and `y = 0.045` through `ssi::plane_nurbs_ssi`, domain
centred at `(0.2, 0, 0.4)` with `floor_scale` 1, measured on a scratch
row (debug, a loaded 4-core box, so times are loose):

| extent | plane | main (`2745f00d77`) | with site 1 |
|---|---|---|---|
| 1 m | `y = 0` | cell budget, 30 s | cell budget, 77 s |
| 1 m | `y = 0.045` | cell budget, 30 s | cell budget, 77 s |
| 4 m | `y = 0` | cell budget, 30 s | 40 branches, 73 s |
| 4 m | `y = 0.045` | cell budget, 32 s | 36 branches, 122 s |

At ε 1e-6 the same four read the same verdicts (96, 108, 95 and 114 s
with site 1). The nine-column wall cut the same way certifies in
seconds (`converging_crossings_certify_no_wrong_pairing`).

## Not diagnosed

Why the 1 m domain spends the budget where the 4 m one does not is not
read. The domain's floor is relative to its extent, so the smaller
extent asks finer cells of a wall whose 38 spans each turn the section
through the plane; the cell count at the refusal and where the cells
pile up are the first things to read.

