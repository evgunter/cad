---
id: main-red-three-test-utils-censuses-unheld-at-e9e7d098f
kind: issue
title: Main red: three test-utils census rows (hand_written_impl_census, reader_census x2) fail on main and no row holds them
status: closed
opened: 2026-12-14
priority: P1
cost: E
branch: pickup/three-test-utils-censuses
pr: 9298
closed: 2026-12-14
---


## Finding

Filed by the UX orchestrator. Two lanes found these red on main's own
tree, PR 9146's delta-3 reviewer and the 9146 lane. The reviewer saw
byte-identical messages on a fresh `origin/main` at e9e7d098f, and
nothing in `work/` held them as of 5de68847c5. They do not run in a
`crates/viewer` PR's gate, so a ux PR does not go red on them; they
are the nightly's.

- `crates/test-utils/tests/hand_written_impl_census.rs`
  `every_hand_written_walk_is_held_to_its_declaration`: hand-written
  impls not held to their declaration on `DriveMemos`
  (`crates/editor-core/src/drive.rs`, `impl core::fmt::Debug for
  DriveMemos`), `Arrivals` (`crates/editor-core/src/eval/wire.rs`,
  and `crates/topo/src/finish.rs`), `CensusedLeaf`
  (`crates/topo/src/finish.rs`) and `Form`.
- `crates/test-utils/tests/reader_census.rs`
  `every_site_that_reads_rust_source_is_in_the_ledger`: an unledgered
  reader in geom-core's `sym_constant_denominator_rows.rs`.
- `crates/test-utils/tests/reader_census.rs`
  `every_site_that_asks_a_scope_question_is_in_the_scope_ledger`.

The causing merges were not bisected. The site owners (editor-core
drive/eval, topo finish, geom-core sym rows) owe the declarations;
`git log -S` on each named type finds the merge.

## Closed (2026-12-14, PR 9298)

The four walks destructure `Self` (`DriveMemos`, `Form`, `Arrivals`, `CensusedLeaf::Finished`). `sym_constant_denominator_rows`' Form-literal scan reads `test_utils::source::code_only`. certify.rs's one-constructor test tells a pattern from a literal by the `=` after its brace, instead of a `"let"` literal (the scope ledger is shrink-only, so the site had to stop asking). No census changed.
