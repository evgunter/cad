---
id: the-join-reads-no-cone-apex-node-that-the-carry-marches
kind: issue
title: The join's node pass reads no cone face, so a ball through a cone body's apex refuses at the seam meridian's curved pierce
status: closed
opened: 2026-12-17
priority: P1
cost: H
branch: sectcone/join-apex-node
pr: 9560
closed: 2026-12-17
---


Split from `the-r3-march-ends-no-branch-at-a-cone-node` when its apex half landed (PR 9527, 2026-12-17); this is that row's "join's half", which it had taken over from `the-join-reads-the-cone-pairs-on-the-value` on 2026-11-24.

Once the carry marches a node's arcs, the join's node pass reads the cone pair's nodes as it reads the equal cylinder pair's: `topo` `boolean/node.rs` `mint_nodes` reads cylinder walls only (`is_wall`) and places a node in each face by `contain::placement_on_carrier`. The pass has to read cone faces too, and decide how an apex node is placed where the cone face reaches its own apex, which is no point inside the face. The apex node's section now carries (PR 9527), so this half has something to read. A body's cone face reaching its apex holds a vertex there, and today the join refuses a ball through that apex before any node pass, at the cone's seam meridian piercing the ball's curved face (`CurvedPierceUnsupported`; pinned by `sweep` `a_cone_with_a_ball_or_a_cone_in_every_order.rs` `a_ball_through_the_cones_apex_refuses_typed_in_every_order`). That pierce is the first thing this half meets.

## Closed (2026-12-17, PR 9560)

The node is read at the pierce, not in `mint_nodes`. A cone face that reaches its apex holds a vertex there, so the apex is never a point inside the cone face for the node pass to place. The pierce of that vertex is what meets the node, and on the partner's face the pierce inserts the vertex itself. `mint_nodes` is unchanged.

PR 9560 reads the node where the pierced face is analytic and its pair's carried section lists the apex as a node:
- the germ leaving the apex is the node's arc end along its ray (`node::apex_arc`);
- the join reads an arc with both ends at the node by the end its chord leaves along (`chord_join::leaving_ray`, `CarriedComponent::place_leaving`);
- the zip reads the apex's one-vertex seam as a node arc's two ends (`zip::one_vertex_sense`).

A spline face, and an apex the section lists as a touch, still refuse `CurvedBooleanUnsupported` at the gate.

Every general pose measured now stops at the finish, on the cone chart's missing image of the arc's fitted carrier at the apex: `a-fitted-section-arc-ending-at-a-cones-apex-has-no-image-on-the-cone-chart` (P1). This row's original pose, the ball's normal square to the seams, still refuses at the seam's touch on the ball, before the pierce: `a-cone-seam-along-a-node-ray-on-a-curved-face-is-an-unsettled-touch` (P2). Pinned by `a_ball_or_a_rod_through_the_cones_apex_reads_its_node_in_every_order` and `a_ball_through_the_cones_apex_refuses_typed_in_every_order`.
