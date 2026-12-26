---
id: an-assemble-deleted-below-an-intersect-strands-its-names
kind: issue
title: Deleting all but one piece of an assemble that an intersect or a cut reads strands what later features select past it
status: open
opened: 2026-12-26
priority: P2
cost: M
---

**What happens** (run,
`a_name_through_an_assembles_piece_refuses_and_is_no_others` in
`crates/editor-core/tests/delete_hands_over.rs`). A block and a second body
are assembled, and the assemble is cut by a tool, or intersected with a box
that holds both. Deleting the second body leaves the assemble with one piece,
so the delete gesture (`continuation::splice`) hands the cut the block. A later
feature that selected one of these then refuses (`SelectResolve`, `Vanished`):

- past a **cut**: the tool's walls, and the pieces that they bound;
- past an **intersect**: every face and edge.

Nothing says so at the delete, since the names spell nothing that was deleted.
A name never lands on another entity. What a cut keeps whole of the block is
right, and so is everything past a union, a blend, a split or a copy.

**Why.** A cut and an intersect of an assemble work piece by piece, and key
what they make by the piece's read. So a wall of the tool is
`[From { A, [From { tool, wall }] }]`, both levels at the cut's own node, and
an edge past the intersect is `[From { A, [From { A, edge }] }]`. Without the
assemble they say `[From { tool, wall }]` and `[From { A, edge }]`. Nothing in
the longer name spells the assemble, so `returned`
(`crates/editor-core/src/continuation.rs`) cannot tell that the outer level
goes.

The cut's half is by N1's rule (`crates/editor-core/src/names/README.md`: "A
cut of a `⊔` keys what it mints by the piece's read"). The rest goes when a
gather passes names on
(`work/refs/a-union-renames-what-its-members-hold-when-one-is-re-pointed.md`,
the third unit). DM6 (`crates/editor-core/REFERENCES.md`) asks for both: a name
that the assemble carried returns to what it carried.

**Done when** that row fails because no name is missed, and the pair that
`every_feature_goes_from_below_every_other` leaves out is in it.
