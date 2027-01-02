---
id: an-inline-refuses-where-a-named-source-or-a-placed-copy-is-picked-from
kind: issue
title: an inline refuses, as a kernel defect, where a named source reads a pick of the instance, or a piece is picked out of its placed copy
status: closed
closed: 2027-01-02
pr: 11500
opened: 2026-12-29
priority: P2
---

Found by a review of PR 11250 and run there (`inline_named` and
`inline_picks` of its probe). Main does the same. The part is an assembly, and
the host instances it.

1. **A named source over a pick.** A placement copies a piece picked out of
   the instance, and the placement's source has a name (`RenameVar`). The
   inline refuses with "this is a kernel defect". An unnamed source is
   written again through the seat of its placement
   (`crates/editor-core/src/refactor.rs`, the loop over `source_readers`),
   since a pick is written in place at a seat alone. A named one is defined
   afresh (`VarDecl::Source`), and that definition may not hold a pick
   (`SourceFault::WrittenInPlace`).
2. **A piece picked out of the instance's placed copy.** The instance is
   copied by a `Place`, and the piece is picked out of that copy, by a cut or
   by a family. The inline refuses as a kernel defect for every reader.

Both are loud, and neither leaves a changed document.

**Wanted:** the inline carries both, or refuses with a reason and a way on that
a person can use.

## Closed

An inline carries both, through `MovedReads`
(`crates/editor-core/src/refactor/moved_reads.rs`). A source is written by a seat
made for it, which can hold a pick, and keeps its name. A path into the
instance's part is mapped from wherever it enters, a placed copy among them.
Tests: `a_chain_of_named_sources_through_a_pick_is_kept_by_an_inline` and
`a_piece_of_a_placed_copy_is_kept_for_a_cut_and_a_family`.
