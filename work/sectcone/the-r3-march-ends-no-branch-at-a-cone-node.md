---
id: the-r3-march-ends-no-branch-at-a-cone-node
kind: issue
title: The ℝ³ march ends no branch at a node, so a cone pair's arcs at its apex node or a crossing tangency are classified and not carried
status: dispatched
opened: 2026-11-22
priority: P1
cost: H
branch: sectcone/r3-node-exit
---



Filed by the cone × sphere / cone × cone door lane (PR 7457).

A cone pair's section lists a node at the apex where it lies on the
partner (`pair_section/cones.rs` `ConeRuledPose::apex_stance`, the
`Node` stance) and at a crossing tangency (`ruling::Crossing`), with
each arc's end there named (`NodeEnds`). The march has no node exit in
ℝ³: `ssi::march_seeds` ends a branch only at the slab or a ball
(`march::SlabExit`, `march::BallExit`), and `pair_section.rs`
`FittedCarrier::component` refuses a `BranchEnd::Node` from an ℝ³
march. So `cones::cone_ruled` gives every arc that ends at a node
refused at the march: `cones::cone_ruled` keeps every arc that ends at a
node the general rung's (`ClassCarrier::General`, its `NodeEnds` and
`NodeSet` listed), and `pair_section.rs` `march_over_the_ball` refuses a
cone pair's section that lists a node, `CarryRefusal::Unminted(NoCarrier::ConeNode)`,
before any march.
the value for the same reason (`pair_section/cone_torus.rs`
`cone_torus`).

C2 already states the chain's node end (`crates/geom-brep/README.md`,
"A chain may end at a node of the section (C5)"), built for the 1×2
lane only (`ssi/node.rs` `node_box`, `march::RectExit`'s node boxes).
At a cone's apex the cone's own gradient vanishes, so the ℝ³ system's
Jacobian drops rank there and the node box is the apex's closed form,
not a Krawczyk zero of `∇φ`.

The work: an ℝ³ exit into a node's box, the arc's carrier fitted on to
the node with the named ray as its end tangent, and limb 3's chain
ending in the node's box, for the apex node and for a crossing
tangency. Witnesses: `crates/geom-brep/tests/cone_pair_section.rs`
`a_nodes_arcs_refuse_the_carry_by_name` flips to a carry (now
`a_nodes_arcs_are_carried_to_the_apex`). The tube's half
of the same gap is `work/ssiedge/an-r3-tube-chain-has-no-node-end.md`.

## The apex node's march half (built on `sectcone/r3-node-exit`)

The apex node's arcs are carried. `march::NodeExit` wraps the slab or
ball exit with the apex's cube: a branch entering it settles toward the
apex (`ends::close_at`, halving the distance down to `NODE_SETTLE_FLOOR`
times the march tolerance) and ends there, the apex its last sample, a
`BranchEnd::Node`. `finish_r3` grades the carrier into the cube
(`ends::node_grades`, reaching `ends::NODE_CUBE_GRADE_SHARE` of the
cube's half-width) and climbs the grade where limb 3 straddles or its
walk of a box's boundary resolves no count. Limb 3's chain ends in the
node's cube (`certify::apex_ends`): `certify::node_cube_half` wide about
the carrier's end, holding the end link's hull and the apex, claimed by
`enclose::apex_alone` (the partner's gradient keeps
`k(â·g)² + d|g|²` negative over the cube, so the apex is its only
tangency and a node, not a touch); the cube absorbs the boxes it holds
(`NodeCubes::close`), the boxes beside it pad at `NODE_PAD_SHARE_R3` of
the chart's share, and `one_arc_r3` reads a box beside the cube linked
only through a boundary solution the cube holds (`ChainEnd::Node`). The
carry names each node end's ray from the box before the cube and the
end tangent (`pair_section.rs` `node_ends`, `spline_implicit::named_ray`)
and checks the marched ends against the listed ones. The debug coverage
reads a ruling's root by both its forms where both divisors stand off
zero, so the root at the apex is read without cancellation.
Witness: `cone_pair_section.rs` `a_nodes_arcs_are_carried_to_the_apex`.

Still open here: the crossing tangency (`ruling::Crossing`), whose
section still refuses `NoCarrier::ConeNode`: its node is a Krawczyk
zero of the pair's tangency, not a closed form, and its cube needs its
own claim; and the join's half below.

## The join's half (moved from `the-join-reads-the-cone-pairs-on-the-value`, 2026-11-24)

Once the carry marches a node's arcs, the join's node pass reads the cone
pair's nodes as it reads the equal cylinder pair's: `topo` `boolean/node.rs`
`mint_nodes` reads cylinder walls only (`is_wall`) and places a node in
each face by `contain::placement_on_carrier`. The pass has to read cone
faces too, and decide how an apex node is placed where the cone face
reaches its own apex, which is no point inside the face. The apex
node's section now carries, so this half has something to read. A
body's cone face reaching its apex holds a vertex there, and today the
join refuses a ball through that apex before any node pass, at the
cone's seam meridian piercing the ball's curved face
(`CurvedPierceUnsupported`; pinned by `sweep`
`a_cone_with_a_ball_or_a_cone_in_every_order.rs`
`a_ball_through_the_cones_apex_refuses_typed_in_every_order`). That
pierce is the first thing this half meets.

