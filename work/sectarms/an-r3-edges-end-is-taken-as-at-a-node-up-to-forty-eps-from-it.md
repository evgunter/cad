---
id: an-r3-edges-end-is-taken-as-at-a-node-up-to-forty-eps-from-it
kind: issue
title: An ℝ³ edge's end is taken as at a cone's apex or a crossing tangency up to 40 ε away from it
status: open
opened: 2026-12-23
priority: P1
cost: M
---
`ssi::certify::cube_ends` takes an end of an ℝ³ chain as at a node where
a cone's apex stands within `NODE_END_SEED` = 4 escalations of it, 40 ε
(`reach(apex, end) <= seed`), or where the cube of that half-width about
it holds the pair's crossing tangency. A chart chain's end is at a node
within ε of it alone (`ssi::node::within`, PR 10021).

Read off the code, and not driven: no row measures how far past an apex
or a crossing an edge may run and still certify as ending there.

**What is owed:** the same rule, an end at a node within ε of it. An apex
is a closed form, so its distance is read directly; a crossing's is the
farthest of the box its zero is contracted to. Measure first how far the
ends that marches lay stand from theirs.
