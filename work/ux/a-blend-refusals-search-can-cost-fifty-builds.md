---
id: a-blend-refusals-search-can-cost-fifty-builds
kind: issue
title: A blend refusal's search for a size that builds can cost fifty builds
status: closed
opened: 2026-12-14
closed: 2026-12-24
pr: 10309
branch: ux/blend-size
priority: P2
cost: M
refs: [a-failure-reads-in-kernel-vocabulary]
---

## Finding

PR 9168 (round 4) has a blend's clearance refusal state a size the door
built in the refused one's place (in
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

## Measured again (2026-12-23)

The search now runs for every clearance refusal, a hole's whole rim and
two chains on one face included, which had none, and takes one more step
down (0.1 of the size tried first): at most 9 tries. Release, on the
plates above and with pairs of edges as well as single ones, 719
refusals:

| | before | after |
|---|---|---|
| state a size | 217, median 11 ms, worst 374 ms (8 tries) | 391, median 13 ms, worst 416 ms (8 tries) |
| state none | 502, median 0.13 ms, worst 329 ms | 328, median 1.1 ms, worst 10 ms (6 tries) |

The worst is still tens of builds of the size stated: a failing try runs
until the decision that refuses it, so the count of tries does not bound
the cost.

## Closed (2026-12-24, PR 10309)

The search is no longer part of a blend. The blend door refuses, and
`sweep::blend::build::what_builds` is asked separately, by an evaluation
whose refusals a person reads (`EvalOptions::remedies`) and not by a
drive's leaves or any run a door makes for itself. Three things hold its
cost down:

- a try stops at the first reading that refuses it, where the door reads
  every pair of bands to name the worst;
- one count, `MOST_EDGES` = 24 edges blended, holds every build it makes,
  the split's included, and none is started that would pass it;
- a cancel is read before every build.

Release, `f64`, 268 clearance refusals (plates with 0, 1 and 9 holes, a
boss, a cone, a cup, prisms of 6, 16 and 24 sides; one edge up to every
edge; 3 to 101 mm; both verbs), what the search adds to the refusal:

| | before the three | now |
|---|---|---|
| median | 32 ms | 16 ms |
| nine in ten under | 592 ms | 67 ms |
| worst | 14.4 s (a 24-gon's cap, 101 mm) | 0.38 s (22 edges of a plate with 9 holes) |

What it gives up: a request of more than 24 edges states no size, since
one build of it already takes 0.4 to 0.8 s.
