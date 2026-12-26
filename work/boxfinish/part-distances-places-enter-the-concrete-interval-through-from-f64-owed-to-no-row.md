---
id: part-distances-places-enter-the-concrete-interval-through-from-f64-owed-to-no-row
kind: issue
title: part_distance's nine parameter places enter the concrete Interval through from_f64 marked concrete, owed to no row
status: closed
opened: 2026-12-20
closed: 2026-12-24
priority: P4
cost: E
refs: [the-place-node-census-of-decided-readers-is-unfinished]
---

Found by PR 9653's review (`boxfinish/place-node`, 2026-12-20).
`topo::clearance::part_distance` enters nine parameter places it chose
(`t0`, `t1`, a fraction of the span, the span's middle, a boundary
station) as `Interval::from_f64(..)` under `// from_f64: concrete — a
parameter place the reading chose, an exact f64` (`part_distance.rs`
~317, 319, 329, 422, 534, 583, 587, 589, 971).

At the concrete `Interval` this is admitted: DL5.2 says code at a
concrete scalar answers for that scalar's contract alone, and an embed
there claims only that the `f64` is exact. So it is no wrong answer
today. What is open is that a place now has a door of its own,
`Real::from_place`, and these nine name none: if `part_distance` is
ever made generic (or read at `Sym`), each becomes a literal the
identity test proves zeros through. Either route them through a
private place step the gate lists, or say in the module why the
concrete scalar is final. Also, which of the nine feed a decision
whose sign depends on which place was chosen is not checked
(`the-place-node-census-of-decided-readers-is-unfinished`).
(boxfinish/place-node lane)

## Closed (2026-12-24, tracker clean-up): not wanted

The row says that the nine sites are admitted as they stand: `crates/geom-core/README.md` DL5.2 lets code at a concrete scalar answer for that scalar alone, and each site is marked `concrete`. The concern is a generic `part_distance` that nobody plans. Which decisions depend on a chosen place is `the-place-node-census-of-decided-readers-is-unfinished`'s question.
