---
id: a-branch-that-leaves-the-ball-within-one-step-is-not-seen-to-leave
kind: issue
title: "A march reads only where each step ends, so a branch that leaves the region's ball and comes back within one step is not seen to leave"
status: open
opened: 2027-01-02
---

Found by the review of PR 12424. Two of its random cut pairs reach it, each grazing
the sphere by about 1e-6 m or less at ε 1e-9. Both answer `Desync("a listed cut end
lies on a closed branch")`, in both orders of the operands, and main gives one of
them the same words. They are `r12424_draw kc 5013 1 1 0 1e-6` and the same with
5014, by the probe `review/PR-12424/probes/r12424_draw.rs` on
`importgate/review-region-bounds`. No other of 3,040 cut pairs does.

`BallExit::after_step` (`crates/geom-brep/src/ssi/march.rs`) asks which side of
the sphere a step's end is on. The chord between two points of a ball lies in
it, so what can be missed is the arc's own bow past its chord: a grazing
crossing whose stretch outside is shorter than a step. Then

- an open branch runs on through the crossing, where the section lists two arcs;
- `march_both` may find the loop closed one way round and cut the other, and
  answers a closed branch.

It refuses and is never silent: each cut end that the section lists has to fall
on a branch's end, and a closed branch has none. But a desync names no cause.

## Done when

A branch is cut at such a crossing, or the pose refuses with a reason that says
the sphere grazes the section.
