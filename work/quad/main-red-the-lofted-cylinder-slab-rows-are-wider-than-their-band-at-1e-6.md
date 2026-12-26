---
id: main-red-the-lofted-cylinder-slab-rows-are-wider-than-their-band-at-1e-6
kind: issue
title: main red: eight rows of a slab through the lofted cylinder's wall read a volume wider than their band at eps 1e-6
status: closed
closed: 2026-12-26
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

## Closed (2026-12-26): the pins moved

**PR 10039's merge (76b0517c73e) widened it**, read on both sides of that
merge at ε 1e-6:

| result | before | after (this row's digits) | band |
|---|---|---|---|
| O∩B | ± 9.779e-7 | ± 1.373e-6 | 1e-6 |
| O∪B | ± 2.822e-6 | ± 2.822e-6 | 7.29e-6 |

That PR stopped cutting a trim image at its own knots, so that what a
measurement costs does not follow how finely the trim was fitted
(`[tolerance.measure]`). The slab's edges are fits on 58 knots, so their
pieces grew. Its body names the wider readings at 1e-6 that this gives, and
each still meets the resolution it is asked for.

So does each of these: the question is ε over the boundary (4.42 m² for
O∩B, 26.9 m² for O∪B), and the band is a quarter of that. The measure stops
at the first round that meets the question, and a round narrows the bracket
about eightfold, so whether it ends in the band is where a round happens to
fall. O∪B has since left its band too (± 1.113e-5; which commit was not
looked for), and at a finer question its next round reads ± 1.355e-6.

O∪B, B∪O, O∩B and B∩O are pinned `Stops::Wide` in both censuses; O∖B
(± 1.6e-6 in a band of 5.8e-6) keeps `Stops::InBand`. It is not the knot rows'
mechanism (`a-loft-cut-exactly-at-a-knot-has-a-volume-pad-as-wide-as-itself`):
the lofted cylinder's walls have no inner knot.
