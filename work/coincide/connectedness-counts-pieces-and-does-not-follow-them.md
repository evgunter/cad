---
id: connectedness-counts-pieces-and-does-not-follow-them
kind: issue
title: The connectedness check counts pieces and does not follow them, so a piece removed hides a piece broken off
status: open
opened: 2026-12-23
priority: P3
design: true
cost: M
---

Found by PR 9816's review (S1, S2), on the check that PR adds.

`crates/editor-core/src/checks/pieces.rs` holds each body to the number
of pieces its inputs state and compares numbers alone (`Counted`). An
operation that takes one piece away whole and breaks another in two
leaves the number where it was, and two readings come out of it:

- **A part broken beside one removed is no finding.** A `⊔` of two
  parts, cut by a tool that swallows one and saws the other in two: two
  go in, two come out
  (`crates/editor-core/tests/review_9816.rs:997`,
  `a_part_broken_beside_one_removed_is_no_finding`).
- **A cut is blamed for its successor's break.** A plate sawn in two,
  then a second cut that removes the offcut and severs the part kept:
  the finding is at the first cut, whose offcut is gone, and asserting
  its two silences the second
  (`crates/editor-core/tests/review_9816.rs:227`,
  `a_cut_that_removes_one_piece_and_severs_another_is_blamed_on_the_earlier_cut`).

Both rows pin the behaviour as it is and turn red when this lands.

The open question is what a piece's identity across an operation is:
which pieces of a cut's result came from which piece of its body. The
names the operation already gives each cell say which operand's cell it
came from, so a piece could be matched to the pieces whose faces it
kept; an operand piece with two such successors is broken, whatever the
total. What a fused piece, or one with no surviving face, descends from
is the part to decide.
