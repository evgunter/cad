---
id: a-split-of-two-solids-by-a-turned-plane-refuses-its-join-order-at-interval
kind: issue
title: A split of an operand of two solids by a turned plane refuses Split(Join(OrderEscalated)) at Interval, where the one solid alone builds
status: closed
opened: 2026-12-22
priority: P2
cost: M
closed: 2026-12-24
pr: 10682
branch: boxfinish/a-second-cuts-ties-are-ties
---

Filed by `bypiece/split-of-overlapping-assemble` (PR 9739), measured
2026-12-22 on its branch.

## Finding

The block 4 × 4 × 4 less a blind pocket 1 × 1 from z 2, split by the
plane through (1.5, 2, 2) with normal (1, 0, 1), read through
`fixture::plane_on_frame` (`crates/editor-core/tests/fixture/mod.rs:1577`),
builds at f64 and at Interval. Assembled with a second block (`⊔`), the
same split builds at f64 and refuses at Interval in the join:

    Split(Join(OrderEscalated { decision: Points, diag: Indeterminate {
      margin: Enclosure { lo: -8.9e-14, hi: 8.7e-14 }, .. },
      predicate: Some("split_join_order_u") }))

for every second block tried: a rod 1 × 2 × 2 through the pocket's floor
edge, the same rod clear of it (y 0 to 1, or y 0.25 to 1), a rod
2 × 2 × 2 from z 2.25, and a rod apart from the block altogether
(x −2 to −1, z 4.5 to 6.5; margin ±1.4e-13). So it is not the
overlap: the join reads a two-solid operand under this plane as it does
not read either solid alone. The margin is centred on zero, which reads
as two points the order compares at one place.

## Where

`topo::split` merges an operand of two or more solids into one before
the pipeline (`crates/topo/src/splitting/mod.rs`, `split`), and the join
(`crates/topo/src/splitting/join.rs`, the `split_join_order_u`
predicate) orders the section's points over the merged body. PR 9739
changes nothing before the finish, so main refuses the same way.

## Pinned

`crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`
`a_split_through_a_pockets_floor_edge_inside_a_rod_keeps_the_slit_its_own`
asserts the Interval refusal for the rod through the floor edge and the
rod clear of it.

## Owed

Find the two points the order compares, and say whether they are one
point of two solids (then the order should not compare them, or should
decide them equal) or a reading the rounded plane makes in band.

## One leaned solid refuses it too (LATHE, 2026-12-25)

A prism of one solid, extruded at a lean and cut level, refuses the same
`OrderEscalated { decision: Points }` at `Interval`, its margin about zero by
1e-15 to 1e-14. Each shape was cut in ten poses (five leans, two heights) at ε
1e-9, and so was the upright prism that it shears to:

| profile | leaned, built | upright, built |
|---|---|---|
| a square, all lines | 0 of 10 | 10 of 10 |
| an L, all lines | 0 of 10 | 9 of 10 |
| obround | 0 of 10 | 10 of 10 |
| a plate with a side drawn in, a bored rounded rectangle, a wavy plate | 0 of 10 each | 9 of 10 each |
| a disc, a ring, a lune | 10 of 10 each | 10 of 10 each |

So it is not two solids, nor a turned plane, nor a curved wall: a crossing of
a leaned strut has its coordinates enclosed, and two crossings that share one
(the ends of a side along an axis) are not ordered. At `f64` all build. The
probe is mode `level` of `crates/step-import/examples/review_10910.rs` on
`lathe/review-10910`.

## Closed by PR 10682

The order compared points of different faces, and is gone. The row's test,
`a_split_through_a_pockets_floor_edge_inside_a_rod_keeps_the_slit_its_own`,
now holds the answer at `Interval`: two solids to a side, as at `f64`.
