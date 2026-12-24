---
id: a-flush-unions-record-parts-where-an-edges-end-moves-along-its-own-line
kind: issue
title: A flush union is never certified over a corner that moves along its own edge: the edges drawn again from that corner hold a direction as wide as the box
status: open
opened: 2026-12-24
priority: P1
---

The blocks `[0, 2] × [0, 1]` and `[0.375, 1.5] × [0, 1]`, a metre high.
One coordinate boxed alone at ±1e-2: the x of a corner of the outer
block's profile, which moves along the edge that both blocks share.
`Sym<Interval>`, ε 1e-9. The intersection takes the `f64` record whole in
every run (15374 on main, 15482 on PR 10113's head).

| corner | the union on main `428f31f417` | on PR 10113's head `01754d724d` |
|---|---|---|
| `(0, 0)`, `(0, 1)` | parts; 4 `curve_pair_pose_parallel` undecided | the `f64` record whole, 14404 |
| `(2, 0)`, `(2, 1)` | parts; 6 `curve_pair_pose_parallel` and 2 `curve_pair_pose_gap` undecided | parts at entry 12803; 2 of each undecided |

**The cause** (traced on the centred pair, corner `(0, 0)`, on main): the
edge from that corner runs along x at every member, but it is described
again as the chord between its two ends, one of them as wide as the box,
so its direction is held as `([0.990, 1.010], 0, 0)`, and one across it as
`([-0.01, 0.01], [-1, -0.99995], 0)`. Whether two such edges are apart
along their lines is then undecided (`curve_pair::pose::line_line`).

PR 10113 (an edge keeps the line it holds) cures the corners at `x = 0`.
What is left at `x = 2` is not traced.

A corner of a profile is as ordinary a dimension as a slide, and a union
that parts is not certified over any range of it.

**Done** when the union takes the `f64` record over each of the four, and
a row holds it.
