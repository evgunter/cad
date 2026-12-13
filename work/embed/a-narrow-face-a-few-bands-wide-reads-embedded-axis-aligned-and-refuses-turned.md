---
id: a-narrow-face-a-few-bands-wide-reads-embedded-axis-aligned-and-refuses-turned
kind: issue
title: A sliver or spike face 2Kε wide reads Embedded axis-aligned and Refused(Budget) turned, on main and on embed/widths-as-signs alike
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

The lane's own narrow-face population did not reproduce it on its two
shapes (`crates/topo/src/narrow_faces_rows.rs`' prisms, default ε, both
scalars, as built, turned `0.7` rad about `(1, 2, 3)` and mirrored): a
spike `1e-2` long opening into a box, far ends `2Kε` apart, and a face
whose cap dips to `2Kε` over its base, both read `Embedded` in every
pose (the spike `31`–`34` candidates, `105`–`112` cells discharged; the
dip `54`–`68`). So the reviewer's bodies, which were not committed, are
the ones to rebuild first.

## What is needed

The reviewer's two bodies as rows, both poses, both scalars; the pair
that spends the budget when turned, and why the axis-aligned reading
decides it (a box's support along an axis, `clearance`'s cells, are the
likely place).
