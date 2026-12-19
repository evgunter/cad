---
id: a-blend-refusals-search-can-cost-fifty-builds
kind: issue
title: A blend refusal's search for a size that builds can cost fifty builds
status: open
opened: 2026-12-14
priority: P2
cost: M
refs: [a-failure-reads-in-kernel-vocabulary]
---

## Finding

PR 9168 (round 4) has a blend's clearance refusal state a size the door
built in the refused one's place (`bound_that_holds`,
`crates/sweep/src/blend/build.rs`): up to 8 whole blends of the request,
5 steps down from the screen's candidate (1, 0.85, 0.7, 0.5, 0.25 of it)
and 3 halvings, each a try whose record is dropped. Every
re-evaluation of the failed node pays it.

Measured in release on the 80 x 50 x 100 mm plate and four holed ones
(holes at the centre r 5, near a long wall r 5, big r 15, a corner r 4),
every edge alone at 120, 60, 49, 28, 22, 12 and 7 mm, fillet and
chamfer: 610 refusals.

- 164 state a size. Median 1.2 builds of the size stated; worst 51 builds:
  the centre-holed plate's edge 0, a 120 mm fillet, 129.9 ms against
  2.55 ms for the 18.6 mm fillet it states, 8 tries; then 40, 39 and 34
  builds on the same plate's edges 7, 1 and 2.
- 446 state none. Median under a microsecond (410 searched nothing);
  worst 105 ms (the corner plate's edge 0, a 120 mm fillet, 5 tries,
  none built).

A failing try costs more than a build: it runs until the decision that
refuses, which on these plates is late in the surgery.

## What would close it

A refusal whose search runs past a few builds made cheaper: a
clearance-only reading of a size (the screens and the rings the surgery
reads, without the carve), which the surgery's interleaving does not
allow today; or fewer, better-placed tries, from where the screen's
pairs and the rings sit rather than from fixed fractions.

