---
id: a-union-over-a-box-with-a-loft-a-little-off-a-block-runs-past-thirteen-gigabytes
kind: issue
title: A union over a box of a loft and a block a little off it runs past thirteen gigabytes
status: open
opened: 2026-12-27
priority: P2
cost: M
---


**By a run** (2026-12-27, main 7b8140d13b8 with PR 11907's 4592f514412, default
ε), `drive` over a union, four leaves, one variable `s` of ±1e-6 that moves the
block's near side or the rod's radius.

- *The loft*: squares of half-side 0.4, 0.9 and 0.4 at heights 0, 1 and 2,
  `v_degree` 2. *Beside it* a block 0.45 × 0.5 × 0.6 whose near side stands off
  the wall at its lower corner, at height 1.5, 1.75 or 1.9. At a gap of 0.02
  each of the three runs past 6 GB and is stopped; at 0.01 one was at 13 GB when
  it was stopped. At 0, 1e-4 and 0.05 to 0.3 the drive answers.
- *The loft of two sections*, 0.9 and 0.4, `v_degree` 1, beside a rod of radius
  0.15: the same at a gap of 1e-4, at each of the three heights.

At `f64` the same documents evaluate. Where the memory goes is not read.
A drive whose witness leaves the pair unread at the glue door refuses before it
gets there, so evaluate the document at `Sym<Interval>` to see it.
