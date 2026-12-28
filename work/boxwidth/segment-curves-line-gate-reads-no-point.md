---
id: segment-curves-line-gate-reads-no-point
kind: issue
title: segment_curve's line gate reads the stride's length only, so a poisoned start beside a positive length is no refusal there
status: open
opened: 2026-12-20
priority: P3
cost: M
---


Filed by BOXFINISH's line-edge lane (PR 9641), by reading.

## Finding

`sweep::skin::segment_curve`'s line arm, and the profile walls'
`side_curve`, gate on the stride's length
(`length.abs().structure_positive()`, in `skin::line_net`). Before PR
9641 the gate was `a.distance(b).structure_positive()`, which a
poisoned end also failed. A line whose length is positive and whose
start (or, at a profile wall, whose end) is poisoned now passes the
gate, and `NurbsCurve3::new` checks weights and knots, not control
points. A validated profile cannot produce one. A hand-built
`SketchLine::along` with a NaN start can.

## What would close it

The gate also refuses a net point that is not whole (`is_poison` on
each coordinate), with a row that hands `segment_curve` a poisoned
start.
