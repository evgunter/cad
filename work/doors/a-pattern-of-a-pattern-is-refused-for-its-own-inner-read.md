---
id: a-pattern-of-a-pattern-is-refused-for-its-own-inner-read
kind: issue
title: Patterning a pattern is refused: the new row reads the family at one index where the binder now has two
status: closed
opened: 2026-12-24
priority: P1
cost: M
closed: 2026-12-25
pr: 10938
---

Found by the unit `doors/lists-keep-their-entries` through the session's ops, with nothing in the product and nothing reading the family.

`P` is a pattern of three boxes (`SessionOp::AddPattern`). `AddPattern { input: P, count: 2, .. }` along another axis is refused:

`IndexedRead { node: Place, fault: IndexRank { seat: Source, found: 1, rank: 2 } }`

**Cause, read.** `DocSession::add_pattern` (`crates/viewer/src/session.rs`) makes a pattern of a pattern one binder: it declares the new index `j` within the inner one, then places `P[i]`. A family's rank is its binder's (`Doc::member_rank_fault`, `crates/editor-core/src/doc.rs`), and declaring `j` has just made that 2. So `P[i]` is short by one index in the same action that needs it, and every press is refused.

So a grid can be made only through the API's `pncad::pattern::grid`. `work/refs/a-rank-change-leaves-readers-unsaveable.md` is the same rank rule seen from a selection.

**Closes when** a pattern of a pattern lands through `AddPattern`, with a row that reads its members where they stand, and one whose inner family a list shows (the takeover then lists the grid in its place, `lists_keep_their_entries`).

**On main too** (the review of PR 10530 ran it there).

**Probed, on `doors/a-pattern-of-a-pattern`.** Neither the order of the edits nor a missing edit is what to repair: the new index must not go in the inner family's binder. Its yield would then be keyed by both indices, so every reader of `P[1]` is short by one (a session refuses to open the document), and a whole read would hold each member once per value of the new index.

A binder of the grid's own, `{i in 0..N, j in 0..2: place(P[i])}`, lands through today's edits. Its six members are in the order of `pncad::pattern::grid`, and a list of `P[1]` and a list of `P` whole still evaluate. With `N` a variable that both binders read, raising it to 4 gives `P` four members and the grid eight.
