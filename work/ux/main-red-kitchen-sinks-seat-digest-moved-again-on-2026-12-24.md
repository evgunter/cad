---
id: main-red-kitchen-sinks-seat-digest-moved-again-on-2026-12-24
kind: issue
title: Main red: kitchen_sink's seat digest moved again on 2026-12-24
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-24
---

Found by ONECOPY on PR 10358's branch, at every ε. `the_sweep_documents_evaluate_to_their_committed_digests` (`seat7_sweep_lowering.rs`) and `the_split_documents_evaluate_to_their_committed_digests` (`seat8_split_lowering.rs`) both read

`kitchen_sink: 0x89ae09e093aaea85 (want 0x839c73b96345e555)`

**Range.** Both pass at the default ε with main at `d2f6c0e86f` merged in, and fail with main at `12a0308dc3`. The branch's own difference is in tests, docs and the STEP printer, none of which the digest reads.

**PR 10323 moves it.** At the default ε, `the_split_documents_evaluate_to_their_committed_digests` passes at `3fa2e4feff`, the first parent of that PR's merge, and fails at the merge, `40ab61d245`, with the digest above. That PR writes a revolve's axis as a line of its profile; its body does not name this digest, so the move reads as unjudged. The row was filed on BOXFINISH while PR 10346 was suspected. The digest had already moved at that merge's first parent, `0fb8928957`, so it is not that PR's.

**Owed.** Say what changed in the body and whether the new body is right, then re-cut both constants. The pin was unjudged already, on `work/germ/the-seat-digests-of-four-documents-moved-at-8072-and-are-pinned-unjudged.md` and `work/formwords/kitchen-sinks-pin-from-7938-was-blessed-without-8072s-move-and-is-pinned-unjudged.md`.

## Closed

**No body and no name moved.** Everything that the digest reads was written out at `3fa2e4feff` and at PR 10323's merge `40ab61d245`: 98,178 lines over the five seat7 documents, of which 208 differ, all in `kitchen_sink`. Each of them differs in one thing, the ordinal of a variable that a name reads (`@id172` reads `@id173`). A revolve mints one variable more since that PR, for its axis line, and the feed holds a variable by its ordinal.

**The body is right.** `the_kitchen_sinks_product_is_its_closed_form` (`crates/editor-core/tests/seat7_sweep_lowering.rs`) holds the document's product to its recipe: its 64 corners to 1e-14, 48 walls of which two are round, at radii 1 and 2, every wall through its four corners, the volume 8.25 + 3π/4 and the area 49 + 3π. Of the names, those of the union, of the cut and of the revolve were read against their cells: each denotes the wall, edge or corner that it says.

Both constants are re-cut, and the two files say that `kitchen_sink` is judged.
