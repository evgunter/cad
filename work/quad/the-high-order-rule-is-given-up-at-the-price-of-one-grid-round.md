---
id: the-high-order-rule-is-given-up-at-the-price-of-one-grid-round
kind: issue
title: The high-order rule is given up at the price of one grid round, where the grid will need several
status: open
opened: 2026-12-24
priority: P3
cost: E
---

(CANAL implementer, `canal/band-measure`.)

## What

The high-order rule for a rational patch (`props/quad/ellipse.rs`,
`budget`) gives a cell up to the grid rules once its readings cost what the
grid's flux costs at round 0, or its area. A grid that cannot meet the target
at round 0 costs more than that, as each later round is paid too, and the
rule may be the cheaper of the two by far.

## Evidence

A quarter cylinder reparameterized to a weight ratio of 100
(`moebius-quarter-cylinder` in
`crates/geom-brep/tests/review_r1_rational_probes.rs`) is one cell of degrees
2 × 1. Its flux needs more readings than its budget, so the grid reads it: a
width of 6.1e-2 m³ at round 0 and 1.45e-8 m³ at the last round, where it stops
short of the row's target. With a flat budget of 64 readings the rule served
the same cell, and the face certified at ε = 1e-12.

## What would do

Price the grid at the rounds that it will take, and not at round 0: from the
round-0 width, which halves at a known rate, to the round's target. The rule
does not see the target today, so the walk would have to hand it down, or ask
the rule again for a cell whose grid reading stays open.

No fillet comes near such weights, so nothing waits on this.
