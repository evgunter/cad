---
id: a-record-on-a-shells-divided-seam-is-carried-by-no-fixture
kind: issue
title: No fixture carries a record on a band's divided seam through the shell, outer or void
status: closed
closed: 2026-12-24
opened: 2026-12-10
priority: P3
cost: M
refs: [8875]
---


Split from `shell-lineage-drops-an-outer-rims-divided-seam` (PR 8875),
which fixed `Shelled::lineage`'s reading of `RimNaming::seam_pieces`
(`crates/topo/src/shell.rs`, the `lineage` fn's seam loop) and pinned the
FATE it states (`crates/sweep/tests/shell_curved_mouth.rs`,
`assert_seam_divided`). That changed what a carry does:
- an outer rim's divided seam `S` was left `Kept` and is now
  `Divided` into `[S, T]` with the ring corners they end on;
- a void's operand seam no longer lists itself among its pieces.

No fixture carries a RECORD over either case. A record needs another
body resting on the seam line of a cylinder-like chart that wraps
between two boundaries (`band_between_boundaries`), placed there by a
union. The boolean's support for a vertex or edge resting on a curved
face's seam has not been measured.

What is owed: a tube whose outer wall is designated open, with a body
touching the wall's seam. Shell it and carry the records
(`ContactRecords::carried_through` over `Shelled::lineage`). Assert that
the record lands on the seam piece holding the touch and passes at rest.
Then build the same on a void band wall (the hollow tube of
`a_voids_band_wall_opens_to_two_bands_of_its_twin`).

## Closed

The shell divides no seam now: a band that wraps between two boundaries is
taken out whole when it is opened, and `RimNaming::seam_pieces` is gone
(`a-wall-does-not-end-square-at-an-opening`). There is no such record to carry.
