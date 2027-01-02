---
id: a-level-split-thirty-eps-below-an-eggs-pole-does-not-answer
kind: issue
title: A level split 30 ε below an egg's pole gives no answer in fifteen minutes
status: dispatched
opened: 2026-12-30
priority: P1
cost: M
branch: ssi/egg-pole-split
---

Found by the review of PR 12336, in release, at f64, ε 1e-9. That PR did not
cause it.

An egg of four walls, 2.3 tall and unweighted, split level 3e-8 below its
pole, had not answered in fifteen minutes, when it was stopped. Three stacks
sampled in it stood in `ssi::exhaust::sweep`. The body is the egg of `sweep`'s
`a_wall_cut_clear_of_its_collapsed_side` with every weight 1.

A refusal would be a right answer so near the pole. A search with no answer is
not: a user cannot tell it from a hang. Whether it ends at all is not known.

`splice/a-plane-a-few-bands-off-a-spline-walls-pole-refuses-to-split` has the
planes along the axis, which do answer, in up to 40 s.

**Done when** the split answers in seconds, built or refused.
