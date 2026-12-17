---
id: the-join-reads-no-cone-apex-node-that-the-carry-marches
kind: issue
title: The join's node pass reads no cone face, so a ball through a cone body's apex refuses at the seam meridian's curved pierce
status: dispatched
opened: 2026-12-17
priority: P1
cost: H
branch: sectcone/join-apex-node
---


Split from `the-r3-march-ends-no-branch-at-a-cone-node` when its apex half landed (PR 9527, 2026-12-17); this is that row's "join's half", which it had taken over from `the-join-reads-the-cone-pairs-on-the-value` on 2026-11-24.

Once the carry marches a node's arcs, the join's node pass reads the cone pair's nodes as it reads the equal cylinder pair's: `topo` `boolean/node.rs` `mint_nodes` reads cylinder walls only (`is_wall`) and places a node in each face by `contain::placement_on_carrier`. The pass has to read cone faces too, and decide how an apex node is placed where the cone face reaches its own apex, which is no point inside the face. The apex node's section now carries (PR 9527), so this half has something to read. A body's cone face reaching its apex holds a vertex there, and today the join refuses a ball through that apex before any node pass, at the cone's seam meridian piercing the ball's curved face (`CurvedPierceUnsupported`; pinned by `sweep` `a_cone_with_a_ball_or_a_cone_in_every_order.rs` `a_ball_through_the_cones_apex_refuses_typed_in_every_order`). That pierce is the first thing this half meets.
