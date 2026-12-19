---
id: a-narrow-face-a-few-bands-wide-reads-embedded-axis-aligned-and-refuses-turned
kind: issue
title: A sliver or spike face 2Kε wide reads Embedded at the origin axis-aligned and Refused(Budget) when turned in plane or moved alone, on main and on embed/widths-as-signs alike
status: open
opened: 2026-12-13
priority: P3
cost: M
refs: [the-widths-of-a-cell-or-a-piece-are-read-as-signs-in-the-certificate]
---


## Finding

From the review of `embed/widths-as-signs` (PR 9120, 2026-12-13): a
sliver face `1e-2 × 2Kε` and a spike face whose far ends are `2Kε`
apart read `Embedded` through `topo::clearance::embedded` as built,
axis-aligned, and `Refused(Budget)` when the same body is turned, on
main and on that branch alike. A body's verdict at the door should not
depend on its pose where the geometry is the same. Not caused by that
branch (the reviewer's measurement on both heads); not traced.

The reviewer's bodies are `crates/topo/src/review_was_probe.rs` on
`embed/widths-as-signs-review-ad2f82` @ `402dd44869` (prisms `1e-2`
tall, default ε). Their poses are turned `0.3` rad in plane and moved to
`(37.1, −12.3)`, and mirrored, turned `−1.1` rad and moved to
`(−3.7, 5.9)`.

Run on that branch's head (2026-12-13), both scalars, at 65 536 pairs:

| body | as built | mirrored at the origin | turned 0.3 rad only | moved only | turned and moved | mirrored, turned and moved |
|---|---|---|---|---|---|---|
| spike, far ends `2Kε` apart | `Embedded` | `Embedded` | `Budget { Pairs }` | `Budget { Pairs }` | `Budget { Pairs }` | `Budget { Pairs }` |
| sliver `1e-2 × 2Kε` | `Embedded` (24–25 discharged) | `Embedded` | `Budget { Pairs }` | `Budget { Pairs }` | `Budget { Pairs }` | `Budget { Pairs }` |

So it is not rotation alone: a shift in plane, with no turn, refuses as
well. Only the body as built at the origin, or mirrored there, reads
`Embedded`.

What does not reproduce it, at `2Kε`:
- this probe's dip, slot and tongue, which read `Embedded` in every pose;
- `narrow_faces_rows`' spike into a box and dip, built, turned `0.7` rad
  about `(1, 2, 3)` with no shift, and mirrored, which read `Embedded`;
- the other reviewer's 144 turned-and-mirrored bodies, which had no
  shift.

This probe's slit at `2Kε` refuses on the budget in every pose, as
built too.

## What is needed

The spike and the sliver as rows, at the origin and moved, both
scalars. Then trace the pair that spends the budget once the body is
off the origin, and why the reading at the origin decides it. Exact
stored coordinates on the axes, and a box's support along an axis in
`clearance`'s cells, are the likely places.
