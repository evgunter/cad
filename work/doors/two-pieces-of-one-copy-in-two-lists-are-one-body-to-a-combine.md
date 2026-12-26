---
id: two-pieces-of-one-copy-in-two-lists-are-one-body-to-a-combine
kind: issue
title: A union of two pieces of one copy, each in its own list, lands in both lists
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [11193]
---

## Finding

A copy of `⊔ [b, d]` has two pieces. One list holds the piece `b` of it, and
another the piece `d` beside other bodies, and the product shows both lists.
The union of the two pieces lands in both lists, so that the product draws it
twice.

`crates/viewer/src/lists.rs` names a body by its node and its place in the
node's value (`Body`), and not by which piece of a copy it is. So the two
pieces are one body to `Planning::places`, whose place is in both lists. Main
before PR 11193 reads them the same way.

Found by the review of PR 11193; its probe is `pieces` in
`crates/viewer/tests/lists_keep_their_entries.rs` on `doors/picks-review`
(`a22c57f3a2`).

## Done when

The union stands in the list of one of the two pieces, by the rule that says so
of any two bodies (`crates/viewer/README.md`, "Where a new body lands"), and
the other piece's entry goes.
