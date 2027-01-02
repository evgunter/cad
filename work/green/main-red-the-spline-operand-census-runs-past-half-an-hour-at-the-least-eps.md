---
id: main-red-the-spline-operand-census-runs-past-half-an-hour-at-the-least-eps
kind: issue
title: The spline operand census is stopped at the nightly's half hour at the least eps on three of four nights
status: open
opened: 2026-12-28
priority: P2
refs: [main-red-cut-cylinders-two-zero-width-rows-run-past-half-an-hour]
---

`sweep::all spline_subtract_intersect_census::every_op_of_a_spline_operand_refuses_typed_or_builds_right`
(slow set) is stopped at 1800 s, the most that a nightly test may run, so it
says nothing at the least ε. Seconds, from the junit files of the full suite:

| nightly | main | least ε | 1e-9 | 1e-6 |
|---|---|---|---|---|
| 51517239357 (12-24) | `b5f71c32d3` | 477 (1e-12) | 424 | 548 |
| 51731502766 (12-25) | `977a256b55` | stopped | 804 | 281 |
| 51902506956 (12-26) | `8ac85a28f1` | 1683 | 1144 | 802 |
| 52062352842 (12-27) | `654cfd53fa` | stopped | 743 | 749 |
| 52231440220 (12-28) | `2d867c8eb8` | stopped | 1007 | 899 |

It took under 8 minutes at 1e-12 on 12-24. Between that night and the next
the least-ε leg took its present name (`least`, 1.37e-12 now) and main took a day's merges; which of those it is
was not looked for. Alone on a cloud box at opt 1 and 1.37e-12 it passes: 1965 s on main
`6d6e2c69068`, and 2029 s with check 9 reading splines (PR 11567), one run
each.

**Closes when** it finishes well inside the half hour at the least ε, by the
cost found and mended or by the row cut into its poses, as
`a_brick_across_the_lofted_cylinders_wall` was.
