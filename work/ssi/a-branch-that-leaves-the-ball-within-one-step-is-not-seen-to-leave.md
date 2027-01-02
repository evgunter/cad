---
id: a-branch-that-leaves-the-ball-within-one-step-is-not-seen-to-leave
kind: issue
title: "A march reads only where each step ends, so a branch that leaves the region's ball and comes back within one step is not seen to leave"
status: open
opened: 2027-01-02
---

Found by the review of PR 12424, by reading. No pose reaches it in the review's
3,040 random cut pairs, down to grazing ones, nor in
`cone_pair_section::a_cut_end_by_a_grazing_crossing_is_read_on_its_own_arc`.

`BallExit::after_step` (`crates/geom-brep/src/ssi/march.rs`) asks which side of
the sphere a step's end is on. The chord between two points of a ball lies in
it, so what can be missed is the arc's own bow past its chord: a grazing
crossing whose stretch outside is shorter than a step. Then

- an open branch runs on through the crossing, where the section lists two arcs;
- `march_both` may find the loop closed one way round and cut the other, and
  answers a closed branch.

In both, the match of the listed components to the marched branches should
refuse, as a desync, which names no cause.

## Done when

A branch is cut at such a crossing, or the pose refuses with a reason that says
the sphere grazes the section.
