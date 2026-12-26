---
id: main-red-the-impl-census-meets-finishing-and-ledger-row-f36-states-no-kind
kind: issue
title: main red: the impl census meets Finishing's Debug, and ledger row F36 states no kind for its respell door
status: closed
opened: 2026-12-26
closed: 2026-12-26
---


## Finding

Two source censuses fail on main at `04eeb5c362`, and the files they read are unchanged at `c7e26bb25f` (2026-12-26). Found by the lane of PR 11591, whose diff touches none of these files.

- `test_utils` `hand_written_impl_census::every_hand_written_walk_is_held_to_its_declaration`: `crates/topo/src/face_boxes.rs:536`, `impl Debug for Finishing<'_, T>`, reads `self.held` with no exhaustive pattern.
- `geom_core` `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists` (`crates/geom-core/tests/flagged_census.rs:849`): row F36 of `docs/predicate-dimension-audit.md:1977` does not state `**Kind: spelling.**`, which the `respell` door that cites it says.

Neither depends on ε: both fail alike at 1e-9, 1e-6 and 1.37e-12.

## Closed (2026-12-26): both greened

- `impl Debug for Finishing` came with PERF's PR 11100 (`65730a7e312`,
  "searches start at the boxes"), reading `self.held` by name. GREEN's round
  11 PR (lane A) destructures `Self` exhaustively, binds the three fields the
  dump does not carry to `_`, and ends in `finish_non_exhaustive`, as the
  census asks. `hand_written_impl_census` passes.
- F36's kind line: as
  `main-red-the-flagged-census-reads-the-sym-questions-proved-as-a-door`
  says, closed beside this one. The flagged census passes.
