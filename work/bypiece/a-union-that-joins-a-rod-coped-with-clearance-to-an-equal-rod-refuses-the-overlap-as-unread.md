---
id: a-union-that-joins-a-rod-coped-with-clearance-to-an-equal-rod-refuses-the-overlap-as-unread
kind: issue
title: A bar that joins a rod's coped end to a rod of the same radius, clear of it, refuses because it cannot read whether they overlap
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [an-op-that-joins-two-pieces-of-an-operand-does-not-settle-how-they-meet]
---

`(end ⊔ rod) ∪ bar` refuses `SolidsOverlap`, unread, though nothing touches. The
`rod` has radius 0.5 and lies along y. The `end` is an upright rod of radius
0.5, `z` from 0 to 1.5, with a level rod of radius `0.5 + g` along y cut from
it, so it stands `g` clear of `rod`. The bar is `[-0.1, 0.1]² × [-0.3, 1]`.

Read on main `b88332018d8` at ε 1e-9, a release build, `g` = 1e-6, 1e-4, 1e-2
and 0.1: every one refuses, in 1.9 to 2.2 s. An `end` of radius 0.4 builds at
the same four, and so does an `end` of radius 0.5 cut by a rod of its own
radius and lifted off by `g`.

The refusal is `fuses_no_overlap`'s (`crates/topo/src/boolean/ops.rs`): the two
pieces' own meet refuses, saying that an edge of the first touches or crosses a
face of the second away from that face's edges. It is about whether they
overlap, and comes before the op asks how the two meet.

## Done when

The four build one solid that passes tier 3′.
