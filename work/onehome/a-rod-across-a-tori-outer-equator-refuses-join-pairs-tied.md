---
id: a-rod-across-a-tori-outer-equator-refuses-join-pairs-tied
kind: issue
title: torus_doors_join's rod across the outer equator refuses JoinPairsTied in the slow set
status: open
opened: 2026-11-18
priority: P2
cost: E
---


`sweep::all torus_doors_join::a_rod_across_the_outer_equator_builds_at_its_volume`
(`crates/sweep/tests/torus_doors_join.rs:153`) subtracts a rod along `x`
through `y = 2.45`, radius 0.1, from the donut. It refuses at the row's
`unwrap_or_else` (`torus_doors_join.rs:83`) with `refused: JoinPairsTied`.

Seen in the nightly slow set (`--ignore-default-filter -E 'not default()'`)
on PR 7088's heads `aafba8b28` and `0e4a88b3b`, in local runs, 4.6 s each.
Those heads change no Boolean or join code, but this isn't checked against
a clean main. `work/embed/log.md:55` saw it on EMBED's instrumented build
and named it on no row. GREEN's
`main-red-eighteen-sweep-analytic-rows-red-on-main-at-the-default-eps.md`
counts "`torus_doors_join` ×3", and its per-row list doesn't name this
row.

Closing it means reproducing it on main. Where it is red there, bisect it
and decide whether the tie the join refuses is a real tie at this pose.

- 2026-12-24 (tracker clean-up): P2, banded: it is unverified on a clean main. If the row is red there, an ordinary subtract refuses, and the band rises.

## Read 2026-12-26 (nothing run)

Can a tie between pairs still refuse here? Only in a round that is not all
mutual. `first_pair` (`crates/topo/src/boolean/join.rs`) now takes
`FreeOf::Band` where every germ is its nearest's nearest, so such a round
commits a tied pair instead of returning `JoinPairsTied`; otherwise it stays
`FreeOf::Nothing` and refuses. A tie between one germ's partners is another
refusal, `JoinPartnersTied` (`nearest_of`). A rod cut on a symmetric donut
likely gives mutual pairs, but the round at this pose was not traced. The test
now uses `rod_y(2.45, 0.1)`, a rod along `y` through `(2.45, 0, 0)`, and its
doc says it builds at its volume. Next step: one run of the test on main.
