---
id: main-red-the-impl-census-and-the-reader-census-meet-three-new-sites
kind: issue
title: Main red: the hand-written impl census meets DriveMemos and Form, and the reader census meets sym_constant_denominator_rows
status: closed
opened: 2026-12-11
closed: 2026-12-24
---


**Found by** ONEROUND's `oneround/box-certify-ask` (PR 7272) running the
slow source walks on its merged tree, 2026-12-11, and measured red on
clean `origin/main` at `c87e3da600` (local run, default ε). Neither file
is in that PR's diff.

- `test-utils`'s `hand_written_impl_census::every_hand_written_walk_is_held_to_its_declaration`
  (`crates/test-utils/tests/hand_written_impl_census.rs:643`) meets two
  hand-written impls that read a field by name with no exhaustive
  pattern: `crates/editor-core/src/drive.rs:1393` (`impl Debug for
  DriveMemos`, `self.table`) and `crates/geom-core/src/sym/form.rs:830`
  (`impl PartialEq for Form`, `self.poisoned`).
- `test-utils`'s `reader_census::every_site_that_reads_rust_source_is_in_the_ledger`
  (`crates/test-utils/tests/reader_census.rs:434`) meets
  `crates/geom-core/tests/sym_constant_denominator_rows.rs`, which reads
  Rust source as text through no door of the shared lexer.

Both are slow-set rows, so only the nightly and a PR whose diff selects
them run them. Not bisected.

## Closed (2026-12-24, tracker clean-up): fixed

`DriveMemos`' `Debug` (`editor-core/src/drive.rs`) and `Form`'s `PartialEq` (`geom-core/src/sym/form.rs`) destructure `Self`, and `sym_constant_denominator_rows.rs` is in `reader_census.rs`'s ledger.
