---
id: a-candidate-that-witness-and-leaf-both-leave-unread-is-certified-over
kind: issue
title: A candidate that witness and leaf both leave unread is certified over
status: open
opened: 2026-12-25
priority: P1
cost: M
---

**By reading, from the review of PR 11155 (2026-12-25). No pose of a whole
document is known.** A drive certifies a leaf whose record is its `f64`
witness's. A candidate left unread (`k_stats::CandidateRead::Unread`) is a mark
of that record, so a leaf that leaves one where its witness did not is split,
and one where both did is no difference and certifies
(`a_candidate_the_leaf_leaves_unread_is_split_and_one_it_answers_turns`,
`crates/editor-core/src/drive.rs`). But a candidate is unread for want of depth
or pieces as well as for what it is, and another member may settle it. Then the
leaf holds a member whose record is another, and whose body may be.

**The pose of one reader.** `stands::certified_in_face` cannot place a point
beside a spline edge that runs 1,000 times to and fro over one segment, at `f64`,
with no escalation
(`a_point_a_spline_edge_ran_out_on_is_undecided_with_no_escalation`). Where no
point of the complex reads a side, `boolean::shell_witness::complex_side`
answers `Against::NoSide` with the candidate unread beside it, at the witness as
over the leaf.

**The readers that can leave one**: `stands` (`climb_cells`, and the shells that
may enclose another), `census`, `loop_crossing`, `kept_reading`, `validate`,
`boolean::{glue, node, ops, point_touch, reduce, vtxfac}`, and `sweep`'s
`blend::reach`. Which of them leave one with no escalation, for a cause that a
member may not share, was not read one by one.

**A cure could stand in two places**:
- the drive, which would take a candidate that the witness leaves unread for a
  question of its own, so that no leaf certifies over it. A split does not
  change the witness, so that refuses the leaf, and every document that now
  certifies over one alike would have to be counted first;
- each reader, which would refuse at the witness where it ran out, or say apart
  "unread, and so at every member" and "ran out".

**Done when** either is built, with a row on a member that settles what the
witness ran out on.
