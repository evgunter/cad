---
id: a-micron-fillet-along-a-bosss-foot-spends-the-pair-budget-against-the-flat-face
kind: issue
title: A fillet of radius 1e-6 along a boss's foot spends the pair budget against the flat face it is tangent to: the walk halves the band along its length
status: open
opened: 2026-12-28
priority: P2
cost: M
---

**A cost, and no wrong answer**: the bodies are valid and the question refuses
them by its budget.

## Finding

`boss_union` of `crates/sweep/tests/review_d2_adv_probes.rs`, the unit cube with a
shallow spherical cap on top, filleted at radius 1e-6 and asked whole, `f64`, ε
1e-9, 65,536 pairs, on PR 12037's head `ddbaf4f3035` (2026-12-28). 18 of the 39
requests whose fillet builds refuse `Budget { Pairs }`, about 30 s each, after
65,410 to 65,514 splits. Every one is the same pair: the cube's top against the
torus band along the boss's foot, the two tangent along a shared arc 1.09 m long.
The other 21 embed, in at most 2,837 splits. At radius 1e-3 all 39 embed, in at
most 7,924. The cube and the turned cube embed at both radii on that head, 35
requests each.

**The bodies are valid as far as was checked.**
- Tier 3 passes each.
- The volume the foot's fillet adds, over `r²`, is 0.7454 at 1e-6 and 0.7387 at
  1e-3, on the line that the same fillet at 0.01 (0.6846) runs to. A trend, and
  no closed form.
- The shared arc is on the plane to 1.1e-16, and no sampled point of the band's
  other edges is on the plane or below it. The band's far rim stands 0.53 to 1.5
  radii off it.

## Reading, not traced

The band turns through most of a quarter turn between its two contacts, so over
its whole width its bend off the plane has no one sign, however short the piece.
The walk halves the longer side, and a band a micron wide is the shorter side
until its length is cut into about a million pieces. PR 12037 cures the bands along straight edges by
reading their side off the bare rate, which does not reach this one.

## Fix

Halve across the band where the pair has failed its certificate at that depth for
the plane's direction. A draft that named the axis at every split freed these and
made other bodies dearer: one of 112 splits spent the budget. So count the splits
of the rows that ask the pair budget before and after.
