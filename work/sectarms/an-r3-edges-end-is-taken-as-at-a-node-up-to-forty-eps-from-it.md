---
id: an-r3-edges-end-is-taken-as-at-a-node-up-to-forty-eps-from-it
kind: issue
title: An ℝ³ edge's end is taken as at a cone's apex or a crossing tangency up to 40 ε away from it
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P0
cost: M
---
`ssi::certify::cube_ends` takes an end of an ℝ³ chain as at a node where
a cone's apex stands within `NODE_END_SEED` = 4 escalations of it, 40 ε
(`reach(apex, end) <= seed`), or where the cube of that half-width about
it holds the pair's crossing tangency. PR 10021 holds a chart chain's end
to a node within ε of it alone.

Read off the code, and not driven: no row measures how far past an apex
or a crossing an edge may run and still certify as ending there.

**What is owed:** the same rule, an end at a node within ε of it. An apex
is a closed form, so its distance is read directly; a crossing's is the
farthest of the box its zero is contracted to. Measure first how far the
ends that marches lay stand from theirs.

## Closed (2026-12-23, PR 10242)

An end is at a node where the node stands within ε of it in space, read
at the farthest of the box the node is held in
(`ssi::node::stands_within`), the rule that PR 10021 holds a chart
chain's end to. The forty ε are how far a node is looked for, and measure nothing.

**It was real, and a finished body held it.** Driven at 1e-6, 1e-9 and
1e-12 before the change:

| the end, from the node | through `certify_rung3` and `EdgeCurve::certify` |
|---|---|
| up to 35 ε past an apex or a crossing | certified, node end |
| up to 35 ε short of one | certified, node end |
| 100 ε past | refused |

- **A described edge reaches it.** A rod's stub whose slanted cap is
  described on the 45° cone it crosses (`set_face_surfaces_describing`),
  its rim running 35 ε past the two crossings or ending 35 ε short of
  them, was accepted, and `topo::finish` finished it, at all three ε.
  Main at 53c87b10ad finishes the body 35 ε past as well, driven at 1e-9.
- **A boolean's edge does not**, in what was driven: the edges of that
  cone and rod's intersection end within `1e-6` ε of the crossing at 1e-9.
- **An imported edge** has its carrier rebuilt from the section, which
  ends at the node. That is read off the code, and not driven.

Now each refuses typed past ε, at 1.1 ε either side, and certifies at
0.9 ε. The rows are `an_r3_edge_ends_at_a_node_only_within_eps`
(geom-brep) and `a_cone_cap_whose_rim_overruns_its_crossing_is_refused`
(sweep).
