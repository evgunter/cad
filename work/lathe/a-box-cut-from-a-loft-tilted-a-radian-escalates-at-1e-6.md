---
id: a-box-cut-from-a-loft-tilted-a-radian-escalates-at-1e-6
kind: issue
title: At 1e-6 a box cut from a loft whose top is turned about an axis tilted a radian escalates
status: open
opened: 2026-12-25
priority: P3
cost: M
---


Found while checking
`work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`
against boxes. Written down only: nothing here is traced.

A unit circle of two half turns from 45°, lofted at v-degree 1 to its copy
turned 0.4 rad about the axis through (1.001, 0, 0) along
(0, cos 1, sin 1). At ε 1e-6, with one wall an arc, all three operations
refuse on both of these boxes:

| Box (x, y, z) | Refusal | Margin |
|---|---|---|
| 0.8 to 1.4, −0.05 to 0.3, −0.4 to 0.4 | `LeverArm(Seam)` | 2.8e-6 m |
| −1.4 to −0.7, −0.3 to 0.3, −0.4 to 0.4 | `PierceCurvature` | 4.6e-6 m |

Both margins are in the band (1e-6 to 1e-5). Main does not build this loft at
all, since its seam turns from convex to concave, so nothing is lost. The
answers are the same with PR 10888 merged.
