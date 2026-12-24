---
id: a-die-corners-box-asks-one-carrier-question-more-than-the-f64-build
kind: issue
title: Over a box on a corner of the die the pip's subtract records one CarrierRead::On that the f64 build never asks, with nothing left open
status: open
opened: 2026-12-24
priority: P1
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

**Not traced:** which reader asks it. A reader that asks a second
question where an enclosure did not settle the first would do it, as
would one that asks as many edges as its window meets.

**Done** when the two records are equal, or the reader that asks records
one answer for both.
