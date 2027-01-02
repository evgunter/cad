---
id: main-red-kitchen-sinks-split-digest-moved-by-2026-12-29
kind: issue
title: Main red (slow set): kitchen_sink's split digest is off its pin since between 12-26 and 12-29
status: closed
opened: 2026-12-29
priority: P1
cost: E
closed: 2026-12-29
---

Found by BORDERS on PR 11467's branch, and the same on main at `8f0bdbcf03`,
at the default ε. `the_split_documents_evaluate_to_their_committed_digests`
(`crates/editor-core/tests/seat8_split_lowering.rs:174`, slow set) reads

`kitchen_sink: 0xcdb02ba7e0eb7b7d (want 0x5e9b4e1d75188b98)`

The other documents of the row hold. **Range:** it held on PR 11467's branch at
`1cdee2a26d`, whose last merge of main is of about 12-26. Not bisected, and
nobody has read what moved. `seat7_sweep_lowering.rs` pins the same document
and was not run.

**Owed:** say what changed in the body or the names, whether it is right, then
re-cut the constant. The method is on
`work/ux/main-red-kitchen-sinks-seat-digest-moved-again-on-2026-12-24.md`
(write both feeds out and compare them).

## Closed

**PR 10868 moved it** (`a314e535e3c`), as it was meant to: a revolve states a line that two of its walls'
charts share as that row (`sweep::swept::rest_shared_row`), and no longer as a witness. Both suites pass at
that merge's first parent, `b547c719aa6`, and read the digest above at the merge.

**Eight edges moved, in nothing but that.** The document's whole feed was written out at `b547c719aa6` and
at `27d96063a83`, 1,433 lines, of which 48 differ. In each, the only difference is the selector of an edge
between a cap of the quarter ring and one of its round walls: the ring has four, and the feed holds the ring
in two places. No name, end, carrier, surface or count moved.

**The rows are right.** Each was read by hand on its two frames, and gives the edge's own points at each
parameter: at radii 1 and 2 on the start cap, and the same a quarter turn on. `the_kitchen_sinks_product_is_its_closed_form` still holds the body to its recipe.

Both constants are re-cut.
