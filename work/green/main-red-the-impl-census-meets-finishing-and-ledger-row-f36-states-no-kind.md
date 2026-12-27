---
id: main-red-the-impl-census-meets-finishing-and-ledger-row-f36-states-no-kind
kind: issue
title: main red: the impl census meets Finishing's Debug, and ledger row F36 states no kind for its respell door
status: closed
opened: 2026-12-26
closed: 2026-12-27
---


## Finding

Two source censuses fail on main at `04eeb5c362`, and the files they read are unchanged at `c7e26bb25f` (2026-12-26). Found by the lane of PR 11591, whose diff touches none of these files.

- `test_utils` `hand_written_impl_census::every_hand_written_walk_is_held_to_its_declaration`: `crates/topo/src/face_boxes.rs:536`, `impl Debug for Finishing<'_, T>`, reads `self.held` with no exhaustive pattern.
- `geom_core` `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists` (`crates/geom-core/tests/flagged_census.rs:849`): row F36 of `docs/predicate-dimension-audit.md:1977` does not state `**Kind: spelling.**`, which the `respell` door that cites it says.

Neither depends on ε: both fail alike at 1e-9, 1e-6 and 1.37e-12.

## Closed (2026-12-27)

`Finishing`'s `Debug` binds its four fields by name, and F36 says that its pick is one of spelling: every span count states
the one branch between the same ends.
