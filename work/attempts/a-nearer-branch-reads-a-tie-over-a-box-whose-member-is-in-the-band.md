---
id: a-nearer-branch-reads-a-tie-over-a-box-whose-member-is-in-the-band
kind: issue
title: The nearer of two branches reads a tie over a box where a member of it is in the band
status: open
opened: 2026-12-26
priority: P2
cost: E
---

`offset_derive`'s `nearer` (`crates/topo/src/offset_derive.rs`) reads two branches
twice. The second time, the farther is held to the place where it was seen to come
near: the foot that `seek_foot` finds, or the gap at the kept piece's middle where
it finds none. Over a box it may find none (`Unproved`) where a member does. The
two then compare different numbers, and nothing is left open.

**One pose of 30,000 drawn certifies** (second review of PR 11234, ε 1e-9): four
boxes answer a tie over a member that is undecided at 1.02 ε, one of them with its
middle's record. In all four the farther branch is 11 ε off, the two bounds are 12 ε
and 50 ε, and the box is 0.02 ε wide. One of them:

- two ellipses with semi-axes 2 and 1, each moved so that its point at 0.7 stands
  square off the point asked of, the first at it and the second 11 ε away;
- spans about that parameter 2 ε and 4.024 ε long, the first with its middle there
  and each end moving with the box.

The draw is `rv2_rows::the_nearer_branch_over_both_tries`, beside `nearer` at
`6e67914614b` (branch `attempts/review-one-sided-door-2`).

**By reading no wrong answer reaches a caller**: `nearest` refuses a tie
(`SectionVerdict::BranchesTied`), as it refuses the member's reading, on another
word. It is a margin made of what an earlier reading chose, which
`OneSided::prunes`' doc warns of.

Done when the second try compares numbers that hold every member's, or the reading
that chose the bound is left open where it parts them.
