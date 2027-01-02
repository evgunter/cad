---
id: a-cylinder-cut-in-three-refuses-its-union-at-a-middle-eleven-tolerances-thick
kind: issue
title: A cylinder cut in three refuses its n-ary union where the middle is 11 ε thick
status: open
opened: 2026-12-28
priority: P2
cost: E
---

## What

The unit cylinder of four arcs, two high, cut at z = 0.7 and 0.7 + 11 ε. One
n-ary union of its three pieces refuses in all six orders at ε 1e-9: two of
them with `FallbackExtentUnsupported`, judging the two ends, and the others in
band. With a middle of 30 or 100 ε all six build. A cone so cut does the same,
all six in band at 11 ε. Seen on 2026-12-25 on a local tree, counting faces
only.

## Cause

Of two faces of one spline wall, the parts of the wall that they cover are
read apart past 12 ε (`crates/topo/src/census/spline_apart.rs`). An analytic
wall has no such reading: it needs a window of its own on an analytic chart.
What reads it instead takes a wider allowance.

## Done when

Two parts of one analytic wall are read apart from the same gap on as two
parts of a spline wall.
