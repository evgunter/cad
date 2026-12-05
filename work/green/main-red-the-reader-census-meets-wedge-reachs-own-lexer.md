---
id: main-red-the-reader-census-meets-wedge-reachs-own-lexer
kind: issue
title: Main red: reader_census finds a hand-written comment lexer in crates/topo/src/wedge_reach.rs's test module that the ledger does not list
status: open
opened: 2026-12-05
priority: P1
cost: E
---


Filed by TESSLANE at PR 8033's closing: the lane found it red on bare main while attributing its own run's reds.

## What

`test-utils` `reader_census::every_site_that_reads_rust_source_is_in_the_ledger` (`crates/test-utils/tests/reader_census.rs`) is red on main. Its message: "these fns spell a Rust comment delimiter as a literal and call no fn of the shared lexer … `crates/topo/src/wedge_reach.rs: fn code_of`". `wedge_reach.rs`'s test module has its own `code_of` (blanks comments and string and char literals by hand) where the tree's readers go through `test_utils::source`.

Measured on `592a6ee643` in a scratch worktree (`cargo nextest run --release`, default ε), red; neither `wedge_reach.rs` nor `crates/test-utils` changed between that commit and `dffcb194b5c`. Reproduce: `cargo nextest run -p test-utils -E 'test(reader_census::)'`.

**Cause:** `1571cc60e76` (2026-12-01, branch `oneround/turn-lever`) added `code_of`. The lane that landed it owes the fix; a note is on ONEROUND's log.

## Done when

`wedge_reach.rs`'s rows read their source through the shared lexer (or `code_of` has a ledger entry with its disposition), and `reader_census` is green on main.
