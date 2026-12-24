---
id: the-merge-after-the-parting-has-arms-no-row-reaches
kind: issue
title: The merge after the parting has two arms no row reaches: the containment fallback's, and the fold of a group the first merge kept
status: open
opened: 2026-12-07
priority: P3
cost: M
---


Filed by HELDRECORDS' `output-merge` lane at its review (PR 8682), from
the reviewer's coverage probe (`heldrecords/review-output-merge-749829`,
a panic at each arm, never fired by the suite).

## What

`boolean/ops.rs` `merge_after_parting` runs the output stage's merge
and join again after `slit::part_riders`. Two of its arms are reached
by no row:

- **The containment fallback's** (`fallback`, ops.rs:8950, the
  `Remerge::fold` call): a parting in a voided or assembled result
  that leaves faces the merge glues. Every witness that parts and
  merges again goes through `boolean_pipeline` (ops.rs:1411).
- **The fold of an earlier group** (`Remerge::after`, ops.rs:1729,
  the `partition` on `f.kept == g.kept || g.absorbed.contains(&f.kept)`
  and the splices after it): the second merge absorbs, or keeps
  again, a face the first merge kept. In the pierce rows
  (`crates/sweep/tests/a_pierce_held_in_a_curved_face.rs`) the first
  merge touches no face of the wall, so the fold never runs.

## Owed

A witness for each, built through the public doors, with the pierce
rows' liveness pin (`live_records`) and naming read over it: a body
voided or assembled whose graft carries an edge lying in a face the
parting divides into a mergeable pair; and a parting that divides a
face the first merge already glued, e.g. a wall the zip leaves in
two coplanar pieces that the first merge joins, then parted along an
edge lying in it.

Re-banded P2 → P3 (2026-12-24, tracker clean-up): unreached arms with no known failure are missing coverage.
