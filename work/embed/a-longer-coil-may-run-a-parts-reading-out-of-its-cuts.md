---
id: a-longer-coil-may-run-a-parts-reading-out-of-its-cuts
kind: issue
title: The tour's coil springs read one part in 3,392 of the 4,096 cuts a reading may take, so a longer or thinner coil may be refused at its budget
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## Finding

Measured on the at-rest gate (`embedgate/merge-main`, `eb80d42a81`) with PR
9959's reading along the cell's normal, `f64`, default ε. A coil is a wire's
wall beside the next turn's: a long curved strip, read by
`topo::clearance::part_distance`.

| test (`demo-tour::all`) | most cuts one reading took | longest idle run before a cut that pays |
|---|---:|---:|
| `loft_junctions::tests::the_coils_junctions_are_shared_rows_of_their_class` | 3,392 | 45 |
| `projectbox::tests::the_round_coils_own_quadrature_is_the_pinned_oracle` | 3,392 | 41 |
| `projectbox::tests::the_coils_volume_gap_converges_at_least_at_second_order` | 3,068 | 46 |

Every one of those readings clears, and the three tests pass. `RUN_CUTS` is
4,096, so 3,392 leaves a sixth of it. The cuts grow with a strip's length over
its width, so a longer or a thinner coil can spend them all.

**How to recognise it:** `BracketBudget { max_bracket_pairs: 4096, near:
Some(..) }` between a coil's wall and a face it shares an edge with, `near`
naming the part. It is a budget and
not the stall (`BandGap`, its separation's low end at zero).

Which edge of the coil takes the 3,392 was not recorded: the probe logged each
reading's counts and not its part.
