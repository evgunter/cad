---
id: a-split-strands-a-pick-whose-path-starts-at-what-it-cuts
kind: issue
title: a split that cuts a member of a kept assembly leaves a pick whose path starts at that member naming nothing
status: open
opened: 2027-01-02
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
