---
id: a-turned-thin-torus-in-an-upper-and-a-lower-half-runs-out-of-pairs-below-a-tenth-of-a-micrometre
kind: issue
title: A torus of ring 2 in an upper and a lower half, turned, spends the pair budget where its tube is about 1e-8 round
status: open
opened: 2026-12-24
priority: P2
---


A valid body refused. `self_intersection_proves_injectivity`'s
`tube_torus_at` (ring 2, its halves sharing the two equators), turned about
`(1, 2, 3)` by `0.7`, measured 2026-12-24 at `2ee18d582d`; `f64` and
`Interval` read alike:

| tube radius | ε | turned |
|---|---|---|
| `1e-5` | 1e-9 | `Embedded`, 4,291 splits |
| `1.37e-6` | 1.37e-12 | `Embedded`, 8,387 |
| `1e-6` | 1e-9 | `Embedded`, 16,579 |
| `1.37e-8` | 1.37e-12 | `Budget(Pairs)`, 65,533 |
| `1.37e-9` | 1.37e-12 | `Budget(Pairs)`, 65,533 |

In its stored pose each is `Embedded` in 243 splits. The pair is the two
halves. Both equators lie in one plane, so it is not the case that
`one_side_edge` reads, and that change moves no count here. Turned, the split
count grows about as the root of the radius's inverse, so the walk cuts the
tube along its length. Not traced further.

Pinned by `a_thin_tube_turned_off_its_stored_pose_is_embedded` below ε 1e-9.
Before 2026-12-24 the turned torus did not finish at ε 1e-12, so it was never
asked.
