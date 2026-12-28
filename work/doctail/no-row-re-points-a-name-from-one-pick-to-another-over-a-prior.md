---
id: no-row-re-points-a-name-from-one-pick-to-another-over-a-prior
kind: issue
title: No test re-points a name from one pick to another over a prior evaluation, the case where a pick's path was left out of the reader's key
status: closed
opened: 2026-12-25
priority: P2
cost: E
branch: doctail/re-pointed-pick
closed: 2026-12-26
pr: 11432
---

A pick's path decides which piece of a copy its reader gets, and no
other input of the reader's key fixes it: the upstream key is the whole
copy's, and a piece keeps its own names, so two picks of one body
standing at two places share both. `content_key`
(`crates/editor-core/src/eval/mod.rs`) and `key_words`
(`crates/editor-core/src/eval/wire/pose.rs`) now key the whole path
(`Doc::pick_path`) of every such read. Found by reading, on 2026-12-25;
three reads left it out:

- a selection in a pick at a seat with no pose role (a fillet's edges, a
  measure's faces), which keyed its names alone;
- a body read of a pick outside `Node::body_reads` (a measure's or a
  clearance's seat), which keyed nothing of it;
- a pick of a pick anywhere, which keyed the outer pick's own steps and
  not the inner one's.

**The state that shows it.** One copy holds one bolt twice:
`whole = pair ⊔ place(pair)`, `copy = place(whole)`, with two named picks
`p1 = copy[pair, bolt]` and `p2 = copy[placed pair, bolt]`, and a named
source `s = p1`. A gap is measured from `bolt.top` read in `s` to a fixed
plane. `DocEdit::DefineVar` sets `s = p2`. The gap's selection variable,
its names and the copy's key all stand, so an evaluation over the prior
served the gap of `p1`.

**The fix is in the tree and no test holds it.** Wanted, beside
`a_selection_of_a_pick_is_read_again_when_its_piece_moves`
(`crates/editor-core/tests/a_pick_of_a_pick_reaches_the_copy_it_reads.rs`):
the edit above, asserting that the evaluation over the prior equals the
fresh one and that the fresh one differs from the prior, for

- the gap over a selection in `s`;
- a placement of `s`, with each pick a pick of a pick
  (`copy[pair][bolt]`, `copy[placed pair][bolt]`).

Each should be red with the two functions above reverted.

**Not verified.** Neither the fault nor the fix was run or compiled where
it was written. That the edit door takes a source re-pointed from one
named pick to another was read off `lower_source_decl` and
`check_source_readers` (`crates/editor-core/src/edit.rs`), not tried.

## Closed

By PR 11432. Three tests in
`crates/editor-core/tests/a_pick_of_a_pick_reaches_the_copy_it_reads.rs`
hold the edit: the gap over a selection, the placement of a pick of a
pick, and a clearance claim, which no earlier test held. The path was
keyed twice, and is now keyed in `key_words` alone, which reaches every
body seat because `Node::operand_rows` starts from `Node::body_reads`.
