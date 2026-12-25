---
id: a-loft-cut-level-over-a-box-runs-out-of-memory
kind: issue
title: A loft cut by a level plane over a box runs past 6.5 GB, where f64 cuts it
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Row 5 of `a-loft-certifies-as-it-stands-and-nothing-cut-from-it-or-joined-to-it-does`, which has the harness.

**The document.** A 2 m square, lofted straight up 1 m to a square of 1.2 m whose size is the variable,
split by the plane `z = 0.4`. The same with a unit square whose far corner is drawn out to 1.3 m.

**Measured.** At ±0.05, ±1e-3 and ±1e-7 the drive runs out of a 5 GB limit. One evaluation at
`Sym<Interval>` over the leaf that holds the nominal, at ±1e-3 / 16, runs out of 6.5 GB. The allocation
that fails in the drive is of 679,477,264 bytes, the same at every width and for both documents. At
6e-11 the drive answers: one leaf, refused, since the `f64` cut leaves readings open. At `f64` the cut
succeeds.

**Not traced:** what holds the memory. A cut across the same walls on a slant refuses instead, in under
a minute.

**Done** when the cut answers over a box, or refuses, in a bounded memory.
