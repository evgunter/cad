---
id: a-cone-seam-along-a-node-ray-on-a-curved-face-is-an-unsettled-touch
kind: issue
title: A cone seam meridian leaving the apex along a node ray of a curved partner leaves the apex section no ruling inside the cone's face
status: open
opened: 2026-12-17
priority: P2
cost: M
---


Filed by `sectcone/join-apex-node`, 2026-12-17, from the measure-first pass of `the-join-reads-no-cone-apex-node-that-the-carry-marches`.

## What

`a_cone_with_a_ball_or_a_cone_in_every_order.rs` `a_ball_through_the_cones_apex_refuses_typed_in_every_order` puts the ball's normal at the apex square to `K`'s axis and to its seams. The sphere's tangent plane there is `x = 0`, and it cuts the cone in its two seam meridians. Those are the section node's two lines. Each seam leaves the apex along a node ray, tangent to the ball's face there. The sweep (`topo` `boolean/reduce.rs` `curved_face_arm`) reads the seam's span as touching the curved face at its end, which is the apex's. The apex then reads its section, whose rulings run along the cone face's own boundary and none inside it, so every run refuses `ApexSection`, `NoRulingInside`. The refusal is typed.

The pose is degenerate: the node's rays lie on the cone face's own boundary edges. So this row needs a seam edge along a node ray read as the node's arc.

## Done when

The tangent-seam pose reaches what the general pose reaches, which today is `a-fitted-section-arc-ending-at-a-cones-apex-has-no-image-on-the-cone-chart`. The pin moves with it.
