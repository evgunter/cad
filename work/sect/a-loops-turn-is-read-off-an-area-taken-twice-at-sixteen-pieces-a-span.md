---
id: a-loops-turn-is-read-off-an-area-taken-twice-at-sixteen-pieces-a-span
kind: issue
title: Which way a spline-edged loop turns is read off a certified area, taken twice at sixteen pieces a span, where a sign is asked
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: E
branch: sect/turn-by-sign
pr: 10881
---


Found on 2026-12-24 by a designer weighing SECT's latency question, and
profiled again by the orchestrator. The file is HONEJOIN's
(`crates/topo/src/loop_winding.rs`, `loop_winding/turn.rs`); SECT builds it,
since it stands between a fitted section and SECT's latency mark
(`a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`).

## Measured

A torus united with a block tilted by 0.05 rad (four ovals), callgrind, whole
process, on `sect/fitted-spans` at `a3562ee921e`, where a fitted section
already holds as few spans as its proof needs:

| | 10⁹ instructions | share |
|---|---|---|
| the whole process | 15.03 | |
| `boolean::join::ring_run_turn` → `Body::planar_run_winding` | 6.23 | 41 % |
| of it, `Region::of` | 3.47 | |
| of it, `Region::turn_of_area` | 2.78 | |

Nearly all of both is `EnclosedSum::at`, and under it
`props::rational_rim::rational_vector_area_split`. On main, whose sections
hold about ten times the spans, the share was not taken.

## Two causes

1. **The area is taken twice.** `EnclosedSum::of` calls `at` at each count to
   find the first one at which every edge has a term, and drops the answer.
   `turn_past` then asks for the same count again.
2. **It is far finer than the question.** `ENCLOSURE_PIECES` starts at 16
   pieces, and a spline counts them *a span*. A loop that a person can see
   has an area many orders past `ε·P`, and the coarsest enclosure would
   settle its sign. A finer count is needed only where the margin is near.

## Done when

The turn of a loop with spline edges costs in proportion to how close its
answer is: nothing is enclosed twice, and a plainly turning loop is settled
at the coarsest count that encloses it, with the certificate unchanged. The
pose above and ball ∪ rod are measured before and after, and a loop near the
bar still climbs to the count that decides it.

Look at the sibling first: `work/spiricarm/the-spiric-lane-reads-a-rational-rim-at-a-rounds-pieces-a-span.md`
is the same reading of pieces as pieces a span, in the volume lane.

## Done (2026-12-24)

`EnclosedSum` holds each count's enclosure once it is taken, and climbs
from one piece a span (`ENCLOSURE_PIECES`: 1, 4, 16, 128, 1024, 8192).
Callgrind, 10⁹ instructions, whole process, and the reader's share of it,
before SCALAR's PR 10675 was merged in:

| | before | after |
|---|---|---|
| torus ∪ tilted block, main's sections | 94.65 (reader 49.38) | 50.45 (5.19) |
| the same on `sect/fitted-spans` at `a3562ee921e` | 15.02 (6.23) | 9.64 (0.85) |
| torus ∪ straight block (`Spiric` edges), on that branch | 0.763 (0.069) | 0.707 (0.013) |
| ball ∪ off-axis rod, on that branch | 3.527 (0.0001) | 3.527 (0.0001) |

Ball ∪ rod gains nothing: no planar face of it is bounded by a section, so
it never encloses an area. A loop near the bar still climbs to the count
that decides it (`spline_rows::a_lens_is_read_at_the_coarsest_count_that_settles_it`).

What is left of the reader is mostly the length:
`a-loops-turn-takes-a-tight-length-where-a-loose-one-would-do`.
