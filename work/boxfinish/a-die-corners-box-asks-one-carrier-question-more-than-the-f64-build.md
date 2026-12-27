---
id: a-die-corners-box-asks-one-carrier-question-more-than-the-f64-build
kind: issue
title: Over a box on a corner of the die the pip's subtract records one CarrierRead::On that the f64 build never asks, with nothing left open
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
---

`die_pips`' `Subtract` at `Sym<Interval>`, ε 1e-9, one coordinate of a
corner of the die boxed alone. Both coordinates of the corners `(1, 1)`
and `(0, 1)`, at ±1e-6 and ±1e-4: it builds and leaves nothing open, and
its record holds 3564 decisions where the `f64` build's holds 3563. The
two part at entry 1336, where the box has a `geom::CarrierRead::On`. The
same at `31fe485dd5` and on PR 10008's branch, at ±1e-6.

ERROR-DESIGN E6 calls a record that differs with nothing decided the
other way a kernel defect, and refuses the leaf as `Parted`. So the pip is
never certified over the die's width or depth.

**Traced, 2026-12-24** (a main where the record holds 3153 decisions and
the box's 3154, parting at entry 1350): what is extra is a
`topo::SeparatingRead::Gap`, read `Negative`. The `CarrierRead::On` is only the
next entry, one place late, so this row's title names the wrong question. The
asker is `boolean/ops.rs`'s `walk_pairs`, whose broad phase takes every pair of
faces whose boxes overlap: over the box it reads the gap of five pairs, and at
`f64` of four. Boxes that touch at the nominal would do it, since a boxed
corner widens one of them (inferred; which pair it is was not read). The box
test's outcome is marked for this, "so two runs whose pruning differs part
there", and decides nothing.

**Done** when the two records are equal, or the reader that asks records
one answer for both.

- 2026-12-24 — **On the pair walk's branch (PR 10503) none of these leaves
  parts** (ATTEMPTS). `die_pips`, one variable at ±1e-6, one leaf: variables 1
  and 3 certify, 0 and 2 stop undecided at the subtract, and 0 the same at
  ±1e-4. The entry this row names was not traced, so what a leaf does once 0
  and 2 decide is not known. The document's one leaf that parts is variable 15
  at ±1e-3, for another reason:
  `an-azimuth-over-a-box-that-reaches-zero-length-reads-angle-zero-and-says-nothing`.
