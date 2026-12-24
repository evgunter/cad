---
id: a-vertex-tied-inside-an-edge-or-a-face-keeps-no-tie-with-it
kind: issue
title: A vertex a record ties inside an edge or a face keeps no tie with that edge or face
status: open
opened: 2026-12-24
priority: P1
---


## Finding

Tier 3′ reads the sides at two vertices a contact record makes one (`tied_vertex::ties_across`, `crates/topo/src/tied_vertex.rs`). A record may also tie a vertex to a point inside an edge or a planar face (`RecordTies::on_edges`, `on_faces`), and the question reads that point as the vertex too. A side that leaves the vertex along the edge, or along the face, is a tangency of the body there, and tier 3′ keeps no fact of it, so a reading held to one refuses. The same goes for two edges a record ties at a point inside both (`RecordTies::meetings`), which `embedgate/tangent-tie` is taking.

It is fail-closed: no body is certified wrongly.

## Fix

Read the two ways along the edge from the vertex's foot as sides of their own, against each side at the vertex. For a face, read the side as `edge_in_corner` reads an edge along a face at one vertex.

## Measured (2026-12-24)

It holds two tests: `sweep::all a_closed_conic_in_the_partners_face::{a_boss_over_a_hole_by_pose, a_boss_over_a_hole_tangent_to_it_turned}`, with PR 10468 and `embedgate/a-rim-through-a-vertex-in-two-halves` in. In six poses (the boss's or the hole's rim vertex away from the touch, the hole a pocket), both unions build, and the test's union of the result with a brick far off is refused, `Uncertified { shared: Vertex(_), arm: Departure }`, between the plate's top and the boss's foot. The first finish holds two ties at the touch. In the second body the plate's rim is one arc that passes the touch, so the record ties the foot's vertex inside it, and neither face holds a tie there.

**What the three boss tests of that file need, in all**:

| test | needs |
|---|---|
| `a_crescents_bodies_read_right_and_pinch_at_one_vertex_pair` | PR 10468 and `embedgate/a-rim-through-a-vertex-in-two-halves`: with both it passes at 1e-9, 1e-6 and 1e-12 |
| `a_boss_over_a_hole_tangent_to_it_turned` | those two, and this row |
| `a_boss_over_a_hole_by_pose` | those two, this row, and its "aligned" `A ∩ B` pin turned to a refusal: that body is malformed (`work/tang/a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material.md`) |
