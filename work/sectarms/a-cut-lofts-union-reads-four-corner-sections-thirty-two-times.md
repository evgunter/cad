---
id: a-cut-lofts-union-reads-four-corner-sections-thirty-two-times
kind: issue
title: A cut loft's n-ary union reads the sections of its four corners 32 times, 6 s of it
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## What

One n-ary union of the three pieces of a square barrel (half widths 1, 1.2, 1 at
z 0, 1, 2, cut at 0.6 and 1.3) reads 32 sections of two spline walls, 5.8 s in a
release build at ε 1e-9, about 0.18 s each (`walk_pairs` in
`crates/topo/src/boolean/ops.rs`, `spline_pair::section_read`). Each is of two
walls that meet along a corner of the loft, in one piece or in two. The loft has
four corners, so these are readings of four pairs of surfaces. Half are the
judgements' and half the fold's.

## What to try

One reading of two surfaces for every pair of faces on them in one operation. The
rows and corners that two faces share are handed to the reading (`spline_known`),
so what is kept has to say which of them it was read with.

Handing the fold what the judgements read is not the first thing to try: a step
merges faces and may move a wall to another description, so it needs a rule for
when a reading still holds.
