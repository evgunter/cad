---
id: a-split-strands-a-pick-whose-path-starts-at-what-it-cuts
kind: issue
title: a split that cuts a member of a kept assembly leaves a pick whose path starts at that member naming nothing
status: closed
opened: 2027-01-02
closed: 2027-01-02
pr: 12546
priority: P1
cost: M
---

Found by a review of PR 11250 (2026-12-29), and split off the row about the
same fault of an inline, which PR 11500 fixed
(`work/refs/an-inline-of-an-instance-that-a-pick-names-as-a-piece-strands-the-pick.md`).

The document keeps `u = ⊔(x, y)` and a copy `c` of it, and a placement reads the
pick of the piece `x` out of `c`. A split cuts `x`. It returns `Ok`, with `u`'s
member re-pointed at the new instance's copy. The pick still says `x`, so the
remainder does not save: "picks no piece: step 1 of its path names no one
operand of the assemble the walk reaches" (run on main and on PR
11500's branch, 2027-01-02, with the same text). The pick may be in place, named,
or through a copy of the copy.

`split` (`crates/editor-core/src/refactor.rs`) writes again what reads the cut
at a seat (`crossing_reads`), and no pick whose path crosses what it cuts.

**Wanted:** the step is written as the member is, and each step after it, which
is the cut's, as the part holds it. `MovedReads`
(`crates/editor-core/src/refactor/moved_reads.rs`) does this for an inline and a
flatten, of one copy; a cut can take several members. Until then the split
refuses, typed, before it changes anything.

## Closed

`split` writes every read of the cut again with `MovedReads`, as `inline` and
`flatten` do. It carries several copies, each onto its own piece of the
instance's copy, and a step through a list of the cut as the part holds it. A
named selection in the cut that only cut nodes read now goes with them, and one
that nothing reads is kept: each was left behind, selecting in a deleted body.

Tests: `a_refactor_carries_every_pick::a_pick_through_a_cut_member_is_kept_by_a_split`,
`a_face_keyed_by_a_pick_through_a_cut_member_is_kept_by_a_split` and
`a_named_read_of_both_sides_or_of_the_cut_alone_is_not_kept`.
