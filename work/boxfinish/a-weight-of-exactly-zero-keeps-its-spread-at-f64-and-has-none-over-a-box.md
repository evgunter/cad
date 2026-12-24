---
id: a-weight-of-exactly-zero-keeps-its-spread-at-f64-and-has-none-over-a-box
kind: issue
title: extent::Spread::weighted answers a point-zero weight and answers nothing for an enclosure about zero
status: closed
opened: 2026-12-22
closed: 2026-12-24
priority: P1
cost: E
pr: 10819
---

Found by PR 9751's review (its sweep's patterns left out `point_value`).

`geom_brep::Spread::weighted` (`crates/geom-brep/src/extent.rs`) gave a
weight that is the point zero both bounds zero, and answered `None` for an
enclosure about zero. So a weight that is exactly zero at `f64` and has
width over a box kept its term in one lane and ended the reading in the
other. It was one-sided: `None` is a refusal at every caller, never another
answer.

**Documents reach it.** A rod and a half ball on its cap, and a rod and a
bell, have a direction drawn at such a weight once the rim's cuts have an
order and a closed edge has no end to choose
(`a-union-on-a-shared-rim-never-certifies-over-a-box`). It was filed P3
from a reading of the callers that found none.

**The cure.** No choice is needed. The greater bound of the weighted sum is
the greater of the two bounds times the weight, and the lesser the lesser,
at every scalar. So nothing is asked of the weight's sign, nothing is
refused, and an enclosure holds every member's bounds. A term is exact where
its reach is, whatever its weight. `Spread::far_side` keeps its refusal, for
a sum that can vanish.

**Closed by** `extent::tests::a_boxed_weights_sum_holds_every_members`,
`extent::tests::a_weight_of_zero_reads_alike_as_a_value_and_as_an_enclosure` and
`link::dir_rows::a_direction_drawn_at_a_weight_about_zero_has_an_extent_in_both_lanes`.
