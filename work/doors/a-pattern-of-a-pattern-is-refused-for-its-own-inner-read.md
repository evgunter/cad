---
id: a-pattern-of-a-pattern-is-refused-for-its-own-inner-read
kind: issue
title: Patterning a pattern is refused: the new row reads the family at one index where the binder now has two
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by the unit `doors/lists-keep-their-entries` through the session's ops, with nothing in the product and nothing reading the family.

`P` is a pattern of three boxes (`SessionOp::AddPattern`). `AddPattern { input: P, count: 2, .. }` along another axis is refused:

`IndexedRead { node: Place, fault: IndexRank { seat: Source, found: 1, rank: 2 } }`

**Cause, read.** `DocSession::add_pattern` (`crates/viewer/src/session.rs`) makes a pattern of a pattern one binder: it declares the new index `j` within the inner one, then places `P[i]`. A family's rank is its binder's (`Doc::member_rank_fault`, `crates/editor-core/src/doc.rs`), and declaring `j` has just made that 2. So `P[i]` is short by one index in the same action that needs it, and every press is refused.

So a grid can be made only through the API's `pncad::pattern::grid`. `work/refs/a-rank-change-leaves-readers-unsaveable.md` is the same rank rule seen from a selection.

**Closes when** a pattern of a pattern lands through `AddPattern`, with a row that reads its members where they stand, and one whose inner family a list shows (the takeover then lists the grid in its place, `lists_keep_their_entries`).

**On main too** (the review of PR 10530 ran it there).
