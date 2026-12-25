---
id: a-plate-of-196-holes-cut-over-a-box-runs-out-of-14-gb
kind: issue
title: A plate of 196 round holes cut over a box runs out of 14 GB, where f64 cuts it in five seconds
status: open
opened: 2026-12-25
priority: P2
cost: M
---

**The document.** A square plate with 14 by 14 round holes of radius 0.3 on a unit grid, one wall at
`13.5 + s`, extruded 1 m, its lower half cut off by a slab. One evaluation at `Sym<Interval>` over
`s = ± 1e-3`; no drive.

**Measured**, at `opt-level` 1, on main at `c1fc8c4d345` and on the branch of check 9's question alike:

- The cut evaluation is killed at 14 GB. At `f64` it takes 4.7 s. The extruded plate alone, over the
  same box, builds in 58 s.
- With 16 holes the process peaks at 0.8 GB and with 36 at 1.8 GB or more (the sample ended before the
  cut did), so it grows about with the number of holes, near 50 MB each.

**Not traced**: what holds the memory. The rows
`a-loft-cut-level-over-a-box-runs-out-of-memory` and
`a-loops-edges-left-unread-over-a-box-start-a-search-that-takes-gigabytes` (PR 11156) are of single
walls or pairs that take gigabytes by themselves. Here no one hole does.

**Done** when the cut answers over a box, or refuses, in a memory that a plate of a few hundred holes fits.
