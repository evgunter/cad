---
id: a-cone-seam-through-a-crossing-tangency-touches-the-partner-unsettled
kind: issue
title: A cone face's seam through a crossing tangency touches the partner's curved face there, so the seam is cut at the node and the pair refuses CurvedBooleanUnsupported
status: open
opened: 2026-12-22
priority: P2
cost: M
---

Filed from `the-join-mints-no-node-at-a-cone-faces-crossing-tangency` (branch `sectcone/crossing-node`), a narrowing of that row.

The node pass now mints a cone face's crossing tangency inside both faces (`topo` `boolean/node.rs` `mint_nodes`, `NodePair::Cone`). Where the crossing lies on the cone's seam meridian, the seam is a generator in the partner's tangent plane at the node, so it touches the partner's curved face there. The sweep cuts the seam at that touch, as it cuts any edge at its touch of a curved face, and the node then stands on a vertex of the cone's operand, which refuses `BooleanError::CurvedBooleanUnsupported` naming a curved wall (a limit).

Pinned by `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs` `a_rod_crossing_the_cones_side_on_its_seam_refuses_at_the_node_in_every_order`: `K` (apex `(0, 2, 0)`, base radius 1, its seam on `−z`) and a rod of radius `0.2` along `x`, tangent inside at `(0, 1, −0.5)`. All six runs refuse so, at ε 1e-9 (local, 2026-12-22).

The work: the sweep already splits the seam at the node; it owes the tag of the vertex there, as it tags an equal cylinder pair's node on a seam (`NodeTag`, `node::claims`); the node pass then mints the node at that vertex. Until then such a crossing is refused. PR 9560's apex row `a-cone-seam-along-a-node-ray-on-a-curved-face-is-an-unsettled-touch` meets the same touch where a seam leaves the apex along a node ray.
