---
id: a-feature-written-once-per-member-gives-no-names-back
kind: issue
title: Deleting a feature written once per member of a pattern strands what later features select past it
status: open
opened: 2027-01-02
priority: P2
cost: M
---

**What happens** (run, in the review of PR 11560). A row of two blocks `xs`; a
fillet written once per member, `F = {k in xs: fillet(xs[k])}`, and yielded;
then a chamfer, a copy, a union with another body, or a cut of `F[1]`; then a
chamfer of that at another upright edge of the block. `F` is deleted by the
gesture (`continuation::splice`). The last chamfer refuses: `NodeGone` past the
chamfer, the copy and the cut, and `Vanished` past the union. Built without `F`,
the same recipe builds. It is the same over a plain block and over a part's
copy. A selection read in `F[1]` itself holds. The lost name is in the delete's
report. Before that PR the copy, the union and the cut refused too; the chamfer
was not run there.

**Why.** `continues` (`crates/editor-core/src/continuation.rs`) says that `F`
continues the family `xs` whole, so what read `F[1]` reads `xs[1]`. The name
that the later body holds cites `F:[Member { at, of: edge }]`.
`Returning::carried_by` takes the name back only from a `From`, and a `Member`
headed at a deleted family sets `strands`, so the whole name stays as it was.

**What is asked.** DM6 (`crates/editor-core/REFERENCES.md`): a name that the
deleted node carried returns to what it carried. Here that is
`xs:[Member { at, of: edge }]`, with the same `at`: the two families have one
index.

**Done when** the recipe above builds past each of the four, over a plain block
and over a part's copy, with a row for each, and
`no_random_delete_moves_a_name_or_strands_one_unsaid`
(`crates/editor-core/tests/delete_hands_over.rs`) draws a family with a feature
written for each member and deletes it. That row draws no intersect, no pick of
a piece, no part within a part and no cut by a list of two tools either: draw
them with it, or say here why one is left out.
