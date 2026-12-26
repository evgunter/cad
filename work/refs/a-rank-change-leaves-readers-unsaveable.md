---
id: a-rank-change-leaves-readers-unsaveable
kind: issue
title: A door that changes a family's rank or a side index's definition admits a document the load door refuses
status: open
opened: 2026-11-10
priority: P1
cost: H
---

Found by the review of PR 6555 (probes P1, P3, P5; the reviewer's `zz_review_probe.rs`).

`DocEdit::DefineVar` re-defining an index `k` as `within` another index `j` gives every family under `k` a second index. The edit door admits it, and every member read of such a family is left at the old rank:
- a selection's `fillet(xs[2])` (P1): evaluation refuses `MemberOutOfRange`, and `persist::save` refuses `Snapshot(SelectionShape { fault: Input(IndexRank { found: 1, rank: 2 }) })` (`crates/editor-core/src/persist/check.rs` `first_selection_fault`, `crates/editor-core/src/edit.rs` `selection_body_fault`);
- a mate side `pattern[1]` read through its plane pose (P3): the same at save, pinned by `crates/editor-core/tests/select_member_read.rs` `the_load_door_holds_a_side_read_through_a_pose`;
- a node seat's `xs[2]` on main (P5): `save` refuses through `Node::input_fault` (`crates/editor-core/src/node.rs`).

The same shape: `DefineVar` turning a mate side's written index into an expression (`k mod 2`) is admitted, and save refuses `SideIndex { k: 0 }` (same test). Until save, the split's interface gather reads no head for that side (`crates/editor-core/src/mate/member.rs` `head_of` → `None`, `crates/editor-core/src/refactor.rs` crossing loop) and skips its crossing as AQ8 SKIP.

The design question: should every door that changes a family's rank, or a written index's definition, re-check the readers it reaches and refuse, or should rank-stale and index-stale reads stay saveable and refuse at evaluation (as an index out of range does)? Done when one is chosen and the door and the load door agree, pinned by P1, P3 and P5's shapes.

PR 10573's review met it again, with `assemble([xs[0]])` and a list that leaves a member out. The second is a new spelling, and it is refused at the edit door on every arm (`crates/editor-core/src/edit.rs` `check_left_out`). A member that is **read** is still admitted, since refusing it is the choice this row asks for. If the answer is to refuse, that function widens to every member read, to the selections that `seat_selections` walks, and to a source's definition (`Doc::member_rank_fault`), and the two rows of `select_member_read.rs` that reach the load door by such an edit change with it.

**Decided** (Ev, PR 11430, 2026-12-26). Neither door refuses: the read is
unresolved, reported by the edit, saved, and refused at evaluation;
DESIGN `[recipe.unresolved]`. The keys come first
(`a-left-out-key-re-points-when-its-family-changes-shape-while-unresolved`),
since a stale key has to show that it is stale. **Review tier: dual**,
since it retires refusals at every edit door and decides what a file may
hold.

**Two more things for this row to give** (the review of PR 11510, which
gave each count of a key its index):
- *An edit that repairs a one-body seat.* A mirror of `xs[2, 1]` whose
  family lost `j` refuses at evaluation, as it should, and no edit of that
  seat mends it: writing the read keeps the two counts
  (`crates/editor-core/src/edit.rs` `set_operand`), and no edit takes one
  away. The operation has to be made again. A list has `SetMembers`, which
  writes an entry whole.
- *A key stated in an edit, of indices that are not the family's.*
  `assemble([ys[m = 1]])`, of a family over `n`, is taken by the edit door
  and refuses at evaluation, though DESIGN `[recipe.unresolved]` has a read
  that an edit writes resolve. The door cannot refuse it as it stands: an
  edit that writes one entry of a list states every other one again
  (`crates/editor-core/src/continuation.rs` `entries`), a stale one among
  them, so it has to tell an entry that is kept from one that is written.
  Only an API caller can write such a key: a typed or a picked one is by
  place.
