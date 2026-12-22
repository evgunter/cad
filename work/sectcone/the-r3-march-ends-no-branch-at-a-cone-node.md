---
id: the-r3-march-ends-no-branch-at-a-cone-node
kind: issue
title: The ℝ³ march ends no branch at a node, so a cone pair's arcs at its apex node or a crossing tangency are classified and not carried
status: closed
opened: 2026-11-22
priority: P1
cost: H
branch: sectcone/r3-node-exit
pr: 9527
closed: 2026-12-17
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
ball exit with the apex's cube, `march::node_cube_half` at the march's
tolerance: a branch entering it, or a step that will not settle whose
chord meets it, settles toward the apex (halving the distance down to
`march::NODE_SETTLE_FLOOR_R3` times the march tolerance) and ends
there, the apex its last sample, a `BranchEnd::Node`. A seed settled in
the cube refuses, naming the node (`SsiError::SeedInNode`), where it
used to be skipped and the count's component left without its branch,
and `march_seeds` reads a seed in a found branch's node cube as no seed
of that branch, so it is marched to that refusal. `finish_r3` grades
the carrier into the cube (`ends::node_grades`, reaching
`NODE_CUBE_GRADE_SHARE` of the certificate's cube) and climbs as the
chart lane's `ends::Ends::finish` does, a level finer while the tube
refuses (`grades_on_r3`: `ends::grades_on`, or a probe whose every
rung's enclosure was refused), up to `ends::NODE_GRADE_LEVELS`, past
which it refuses typed (`SsiError::NodeGradesExhausted`, the finest
level's refusal inside). Narrow cones on oblique axes need the climb: at
half-angle 0.2 about `(1, 1, 1)` every rung refuses at the coarsest
grade at every band, and the pose carries two or three levels finer
(`a_narrow_cones_node_is_carried_by_climbing_its_grades`). Its limit
today: a narrow cone (half-angle 0.3 or less) on an oblique axis against
a wall at ε 1e-6 exhausts the climb, the first box beside the cube as
wide as its distance from the apex, whose enclosure stays refused at
every level; pinned by
`a_narrow_oblique_cone_against_a_wall_exhausts_its_grades_at_the_widest_band`
and filed at
`a-narrow-oblique-cone-against-a-wall-exhausts-its-node-grades-at-the-widest-band`.
Limb 3's chain ends in the node's cube
(`certify::apex_ends`): the same `node_cube_half` at the band's
escalation about the carrier's end, the end at the node where a cone's
apex stands within the seed reach of it and the partner's value there
is decided Zero, the cube holding the end link's hull and the apex and
claimed by `enclose::apex_alone` (the partner's gradient keeps
`k(â·g)² + d|g|²` negative over the cube, so the apex is its only
tangency and a node, not a touch), halved while the claim fails and it
still holds the end link, and refused, naming the chain's end and the
widest cube, where none is claimed (`OneArcRefusal::NodeUnclaimed`,
which a unit row reads against a plane touching the apex and no section
row reaches: a pose whose claim needs a cube narrower than the end link
holds its witness in the march's cube first). The claim is of tangency
alone; another component crossing the cube clear of the apex is marched
from its own witness, and the carry's match refuses a branch whose
ends are not its listed component's. The cube absorbs the links it
holds before the cover's clearance is read or its boxes halved
(`NodeCubes::trim`, `NodeCubes::close`): over a box hugging the apex on
an oblique axis the cone's enclosure is refused, which had left every
rung unmeasured (`TubeProbeSilent`). The boxes beside the cube pad at
a quarter of the chart chain's share of their distance from the apex
(`certify::NODE_PAD_SHARE_R3`), a measurement of the debug coverage's
cost alone: once the coverage's cells are budgeted by the tube's boxes
(`ruling::COVERAGE_CELLS_PER_BOX`), every witness pose at ε 1e-12
carries and its coverage closes at a share of one, a half and a
quarter, the wider shares in more cells; and `one_arc_r3` reads a box beside the cube linked only
through a boundary solution the cube holds (`ChainEnd::Node`), and a
chain of cubes alone as no arc. The carry names each node end's ray
from the box before the cube and the end tangent (`pair_section.rs`
`carried_node_ends`, `spline_implicit::named_ray`) and checks the
marched ends against the listed ones. The debug coverage reads a
ruling's root by both its forms where both divisors stand off zero, in
their meet (`Iv::meet`), an empty meet a debug assertion; no row pins
the meet, since on every pose the rows read each form alone already
holds the root in one cell, so the meet changes no cell the check
reads, and the empty meet's assertion is what a wrong form would trip.
The debug coverage's cells are budgeted by the tube's boxes as well
as by the fixed count (`ruling::COVERAGE_CELLS_PER_BOX`): oblique
spheres through the apex near the critical tilt at ε 1e-12 hold eight
to twelve thousand boxes, which the fixed count ran out on before every
meeting was read, an assertion of a missed branch where every meeting
was in a box (`a_partner_near_the_critical_tilt_on_an_oblique_axis_is_covered`).
Witnesses: `cone_pair_section.rs` `a_nodes_arcs_are_carried_to_the_apex`
(the `z` axis and the oblique `(1, 1, 1)`, a ball and a wall, both
orders; the oblique poses pin the grading and its depth) and
`a_partner_near_the_critical_tilt_carries_or_refuses_its_seed_in_the_node`
(two spheres and a wall near the critical tilt: the seed refusal and
the march cube's size at ε 1e-6, the cube's narrowing at 1e-9, and,
through the debug coverage, the cube's claim at 1e-6; at 1e-12 the
wall's pose escalates its ruling cut before any march, and the row
skips it there, filed at
`a-wall-near-the-critical-tilt-escalates-its-ruling-cut-at-the-finest-band`);
`march.rs`'s `NodeExit` rows pin the seed refusal, the settle loop and
the unsettled step. `NodeExit::passes` is an accuracy guard no row can
tell is there, as `RectExit`'s is.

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


## Closed (2026-12-17, PR 9527)
The apex node's half landed: the ℝ³ march ends a cone pair's arcs at its apex node and the carry takes them, within the limit filed as `a-narrow-oblique-cone-against-a-wall-exhausts-its-node-grades-at-the-widest-band` (P3). The two remaining halves are their own items: `the-r3-march-ends-no-branch-at-a-crossing-tangency` (P1) and `the-join-reads-no-cone-apex-node-that-the-carry-marches` (P1). (SECTCONE orchestrator)
