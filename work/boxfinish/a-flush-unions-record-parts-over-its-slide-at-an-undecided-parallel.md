---
id: a-flush-unions-record-parts-over-its-slide-at-an-undecided-parallel
kind: issue
title: A block flush inside another unions over a box on its slide but is never certified: edges redrawn from two sliding ends hold a direction as wide as the box, and whether two of them are apart along their lines is undecided
status: open
opened: 2026-12-23
priority: P1
cost: E
---

Measured on main `c05f211210`, ε 1e-9, `Sym<Interval>`, on the document of
`editor-core` `a_flush_pair_unions_over_a_box_interval`: the blocks
`[0, 2] × [0, 1]` and `[0.5, 1.5] × [0, 1]`, a metre high, one sliding
along x by ±0.01.

- **The intersection takes the `f64` build's decisions**, all 15374 in order.
- **The union builds, and its record parts** (13889 at `f64`, 14569 over
  the box), so no leaf of it can certify. The first part, at entry 12847,
  is a `curve_pair_pose_parallel` that `f64` decides negative and the box
  leaves undecided. Undecided in all: `curve_pair_meet_same` 14,
  `curve_pair_pose_parallel` 8, `bool_overlap_cut_order` 3,
  `curve_pair_pose_gap` 2.

It parted at the same question at `5aa1890195`, before PR 9931.

## The first undecided pair

Two edges that meet square (`curve_pair::pose::line_line`):

- a horizontal one along x at `y = 0`, from `x ∈ [-0.01, 0.01]`, whose
  direction is held as `([0.990, 1.010], 0, 0)`;
- a vertical one along y at `x = 0.5`, held as `(0, -1, 0)`, exact.

The first runs along x at every member, so its direction is `(1, 0, 0)`
there. The offset less the tilt over the overlap's half reads
`[-2.6e-4, 3.2e-4]`; at `f64` it is decided negative.

Of the others printed, a later one is an edge along y held as
`([-0.01, 0.01], [-1, -0.99995], 0)`, the same thing across the edge.

**The cause** (inferred from the directions): each of these is a chord
between two vertices of which at least one is as wide as the slide, so it
is worth the box's width over the edge's length.

## What may cure it

PR 10113 (an edge keeps the line it holds where it is described again or
joined) and PR 10137 (the census and the point-in-loop walk read along
the held line). `line_line` reads the carrier the edge holds, so 10113 is
the one that bears on this. Not run with either.

**Done** when the union's record is the `f64` build's over the slide and
the row pins it whole, as it does the intersection's.
