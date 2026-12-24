---
id: two-topo-test-modules-hand-roll-a-body-finder-test-utils-source-has
kind: issue
title: wedge_reach.rs and euler.rs test modules each hand-roll body_of, a brace matcher that test_utils::source's item_body and balanced_end already provide
status: closed
closed: 2026-12-24
opened: 2026-12-05
priority: P4
cost: E
---


Found by the style review of GREEN's PR 8381 (`green/census-batch`). That PR
moved `crates/topo/src/wedge_reach.rs`'s test module off its own `code_of`
onto `test_utils::source::code_only`, but left its `body_of`
(`wedge_reach.rs`, `mod wedge_reach_rows`), a hand-written brace matcher
whose `code.find(function)` is a bare substring search and can land on a
mention rather than the definition — the hazard `test_utils::source::item_body`'s
doc names. A second copy, `fn body_of(code, head)`, is in
`crates/topo/src/euler.rs` (near line 7535). Find the rest with
`rg -n 'fn body_of|depth \+= 1' crates/*/src`.

**Owed:** route both through `test_utils::source::item_body` (or
`balanced_end`) and delete the local copies.

## Closed

`wedge_reach.rs` reads bodies through `test_utils::source::item_body`.
`euler.rs` already did.
