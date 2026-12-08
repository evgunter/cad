---
id: main-red-off-axis-sphere-bodies-walk-past-their-split-ceiling
kind: issue
title: main red: off_axis_sphere_bodies_hold_within_a_small_walk holds but splits past its ceiling (247 against 129 measured)
status: closed
closed: 2026-12-03
pr: 8108
opened: 2026-12-03
priority: P1
cost: M
---

Found by EMBEDCHART's `embedchart/sphere-corner` fix pass (PR 8049),
which edits the test file and so runs its slow rows. The same count
reproduces with `crates/topo/src/injective.rs` replaced by main's
(`01a293b5d5`), dev profile at opt-level 1, so it is main's.

## What

`sweep`'s
`self_intersection_proves_injectivity::off_axis_sphere_bodies_hold_within_a_small_walk`
(slow set): the first union, "head x 0.1", still `Holds`, but at 247
splits against its measured 129 and ceiling 169
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`,
`off_axis_sphere_bodies_hold_within_a_small_walk`'s `holds`):

    head x 0.1: 247 splits, measured 129: CellReceipt { candidates: 3,
      discharged: 250, violated: 0, within: 0, refused: 0, splits: 247,
      outside: 75, certified: 40, by_kind: 2, abandoned: 0 }

The later unions are not reached (the row stops at the first).

## Owed

The merge that moved the count (chart-image, PR 8050, merged at
`3869c00125`, is the nearest candidate: it changed what the sphere's
curved readings read), and either the cost brought back or the row
re-measured with its cause.

## Closed (EMBEDCHART, 2026-12-03)

Fixed by PR 8108 (`embedchart/sphere-split-cost`): a sphere face beside an off-axis circle is read in its pose wherever one reads it, instead of the stored row's enclosure-only reading. `off_axis_sphere_bodies_hold_within_a_small_walk` passes on the runner at `da1643a4d4`. Duplicate of `work/embedchart/an-off-axis-sphere-body-costs-247-splits-against-its-ceiling-of-129-since-chart-image.md`.
