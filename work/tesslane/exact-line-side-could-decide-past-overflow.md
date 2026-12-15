---
id: exact-line-side-could-decide-past-overflow
kind: issue
title: geom_core::exact::line_side answers None where a product overflows, though the exact dyadic could now decide there
status: open
opened: 2026-12-15
priority: P3
cost: E
---


Found while moving the exact arithmetic to one home (`the-exact-arithmetic-has-two-homes-in-five-copies`).

## What

`geom_core::exact::line_side` decides its sign through Shewchuk's static filter, then the exact expansion `[dir, p, q] − [dir, p, o] − [dir, o, q]` (`triple_product`, which is `det3` at `Expansion`). It answers `None` wherever that expansion is not finite: a product overflowed, or a coordinate was not finite. Since the exact dyadic (`geom_core::exact::Dyadic`) and the one orientation body (`det3`) exist, the overflow case could be decided exactly: `det3` at `Dyadic` on the same finite inputs has no range to leave. Only a NaN or infinite coordinate is past every instance.

The move kept `None` where it was, so that nothing observable changed (the row `exact::tests::line_side_answers_what_it_did` holds the door to its earlier body). Whether the door should decide there is a question of its own.

## Who reads it

One shipped reader: `editor-core` `resolve/pick.rs` (`line_side(dir, …).map(|o| o as i8)`, the pick ray against a segment). Its `None` is a ray whose products leave `f64`'s range.

## What closing it takes

Fall back to `det3::<Dyadic>` where the expansion is not finite and every coordinate is; keep `None` for a non-finite coordinate. Then decide whether pick's handling of `None` stays as it is.
