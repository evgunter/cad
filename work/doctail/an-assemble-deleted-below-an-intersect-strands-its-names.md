---
id: an-assemble-deleted-below-an-intersect-strands-its-names
kind: issue
title: Deleting all but one piece of an assemble that an intersect reads strands what later features select past the intersect
status: open
opened: 2026-12-26
priority: P3
cost: M
---

**What happens** (run, `crates/editor-core/tests/delete_hands_over.rs`, the
excluded pair of `every_feature_goes_from_below_every_other`). A block and a
second body are assembled, the assemble is intersected with a box that holds
both, and an edge of the block is chamfered on the intersect. Deleting the
second body leaves the assemble with one piece, so the delete gesture
(`continuation::splice`) hands the intersect the block. The chamfer then
refuses (`SelectResolve`, `Vanished`). A union or a cut in the intersect's
place is right.

**Why.** An intersect of an assemble works piece by piece, and names what it
keeps twice at its own node: `[From { A, [From { A, edge }] }]`, both levels
keyed by the piece's read. Nothing in that name spells the assemble, so
`returned` (`crates/editor-core/src/continuation.rs`) has nothing to return.
Without the assemble the intersect says `[From { A, edge }]`.

It goes when an intersect passes names on
(`work/refs/a-union-renames-what-its-members-hold-when-one-is-re-pointed.md`,
the third unit). DM6 (`crates/editor-core/REFERENCES.md`) asks for it: a name
that the assemble carried returns to what it carried.

**Done when** that pair is no longer excluded from the row.
