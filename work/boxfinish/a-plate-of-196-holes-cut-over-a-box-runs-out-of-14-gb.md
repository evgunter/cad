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
- At fewer holes, the peak of the cut's evaluation: 0.43 GB at 4 holes, 0.71 at 9, 1.20 at 16, 1.95 at
  25 and 3.34 at 36. So it grows by about 55 MB a hole at first, and by about 125 MB from 25 to 36.

**What holds it**: the symbolic session's tables (`geom_core::sym::Session`: `nodes`, an entry per
distinct expression, and `forms`, their normal forms), which only grow while the evaluation runs. A heap
profile of 16 holes, 985 MB at its peak, has 460 MB of hash tables (340 MB of them the one `nodes`
allocation) and 505 MB of forms. `nodes` doubles as it fills, so the peak moves in steps, and a node fewer
shows in it only where it saves a doubling.

**Who fills it**, by the call stack at every 4,096th new node, in units of 4,096:

| holes | 4 | 9 | 16 | 25 | 36 |
|---|---|---|---|---|---|
| all | 196 | 428 | 831 | 1452 | 2348 |
| A: a face's ball about each vertex on it | 8 | 36 | 106 | 256 | 525 |
| B: which side of a new loop each ring lies on | 8 | 30 | 88 | 202 | 404 |
| the rest | 180 | 362 | 637 | 994 | 1419 |

A and B grow as the square of the holes, about `0.72 n²` together. The rest is linear, about `39.5 n`.

## The two parts

- **A**: the window of a divider's section (`boolean::sectors::section_span`), read on every face and used
  on a cylinder and a cone alone. The plate's cut face is a plane. Read only where it is used, the cut of
  36 holes makes 21% fewer nodes (2,314 to 1,818 of the units above, on main `590ae90d2c4`) in 39 s for
  61 s, and holds the same 3.05 GB at its end; its peak rises from 3.25 to 3.71 GB. At 49 holes it spares a
  doubling, and the peak falls from 5.91 to 3.29 GB. It is a patch of its own, apart from PR 11199.
- **B**: `chord_join::ring_side` asks each ring's side of each new loop, and each ask reads the loop's whole
  reach (`containment::extent_from`), a fact of the loop. Open, after the unit that makes `ring_side` one
  reader (`loop_side`).

**What they bring at 196 holes** (an estimate, from the fits, 81 bytes a slot of `nodes` and about 40 MB a
hole of forms): about 30 GB today, 19 GB without A, and 13 GB without A and B. So the two by themselves do
not fit a plate of a few hundred holes in 14 GB. What stays is linear in the holes, and has its own row:
`the-symbolic-session-keeps-every-node-and-form-until-the-evaluation-ends`.

The rows `a-loft-cut-level-over-a-box-runs-out-of-memory` and
`a-loops-edges-left-unread-over-a-box-start-a-search-that-takes-gigabytes` (PR 11156) are of single walls
or pairs that take gigabytes by themselves. They fill the same tables from other readers: neither A nor B
is theirs, and the reader that PR 11156 cures is not met here.

**Done** when neither A nor B is read once a pair: the nodes that a hole adds do not grow with the holes.
