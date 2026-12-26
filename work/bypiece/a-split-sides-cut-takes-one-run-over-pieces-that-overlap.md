---
id: a-split-sides-cut-takes-one-run-over-pieces-that-overlap
kind: issue
title: A document's cut or meet of a split side whose pieces overlap refuses, though the kernel builds it solid by solid
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## Finding

A document's `−` or `∩` of an assembly is distributed over its pieces
(`crates/editor-core/src/eval/wire/distribute.rs`). A body that holds two
overlapping solids and is no assembly's value, such as one side of a split
of crossed bars, has no pieces to distribute over, and goes to the pair
Boolean whole. A tool through both solids then refuses `JoinDesync`, at f64
and at `Interval`: pinned in
`crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`
(`a_whole_body_boolean_of_a_side_holding_both_crossed_bars_refuses`).

The kernel has the answer: `topo::boolean_by_solid` runs once for each
solid and publishes each run with the solids it read
(`crates/topo/README.md`, `[topo.by-solid]`). No document takes it.

## What a fix needs

- A name for what two runs both hold. A wall of the tool inside both solids
  is in the result twice, and both copies descend from one face of the
  tool. The distribution tells such copies apart by the read that each piece
  came through (`names::name_assemble`), and the solids of a split side came
  through one read.
- The runs' rows and records assembled as `distribute::assembled` does it,
  which has the kernel's half already in `SolidRuns`: each run's naming and
  records are about the operands as the document holds them.
- `work/tally/the-editors-distribution-over-a-seat-retires-for-the-kernels-whole-body-boolean.md`
  is the same step from the other end: with it the document has one path for
  both.

## Done when

The pinned row's cut and meet build, at each solid's own volume, with every
face named.
