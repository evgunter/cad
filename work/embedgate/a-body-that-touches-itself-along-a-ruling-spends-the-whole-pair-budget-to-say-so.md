---
id: a-body-that-touches-itself-along-a-ruling-spends-the-whole-pair-budget-to-say-so
kind: issue
title: A body that touches itself along a cone's ruling spends the whole pair budget before it is refused
status: open
opened: 2026-12-29
priority: P3
cost: M
---

## Finding

The notched cone of `a_slit_tip_at_a_cone_apex_reads_its_full_turn`
(`crates/topo/tests`) holds a cavity that touches its wall along one ruling, at no
distance. Asked with no contact record, `clearance::embedded` refuses it, rightly:
`Sliver`, a length between 0 and 1.1e-8, at 1e-9. It takes about 65,500 splits of a
budget of 65,536 to say so, 7 to 18 s a body at optimisation level 1. The pair is two
plane faces of the cavity, or the wall and one of them, in cells all along the ruling.

`reach_cone_split::a_turned_pockets_corner_on_the_arc_parts_two_chords` holds four
halves of the same kind, 65,516 to 65,518 splits each.

A length whose lower end is zero over a whole edge can't be parted by any cell, so the
walk could say it once for the edge. Not traced further.

## Close when

Such a body is refused in a fraction of the budget, with the same verdict.
