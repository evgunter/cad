---
id: main-red-the-lofted-cylinder-slab-rows-are-wider-than-their-band-at-1e-6
kind: issue
title: main red: eight rows of a slab through the lofted cylinder's wall read a volume wider than their band at eps 1e-6
status: open
priority: P1
opened: 2026-12-24
---

## Seen (2026-12-24, main at d87b46269, a build of its own)

Red at ε 1e-6, all on the slow list, so no per-PR run asks them: `b_meet_o_and_b_less_o`,
`b_union_o`, `o_less_b` and `o_union_b` of
`a_slab_through_the_lofted_cylinders_wall`, in both `spline_spiric_operands`
and `spline_subtract_intersect_census` (`crates/sweep/tests`). Each stops at
`common/op_census.rs`'s `Stops::InBand` pin:

> pinned within its band 1e-6, and it is wider: V = 0.4947417118639055 ± 1.3734321923949792e-6

PR 10291's merge of that commit reads the same digits. The same rows'
1e-12 siblings were not asked. Which commit widened it is not known.

## Owed

The commit found by bisection, and then either the width restored or the
pins moved to `Stops::Wide` with the reason.
