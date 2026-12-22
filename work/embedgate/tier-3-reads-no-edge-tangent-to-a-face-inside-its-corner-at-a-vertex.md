---
id: tier-3-reads-no-edge-tangent-to-a-face-inside-its-corner-at-a-vertex
kind: issue
title: Tier 3 reads no edge tangent to a face inside the face's corner at a vertex, so the body's tangency DESIGN lists keeps no fact
status: open
opened: 2026-12-22
priority: P1
cost: M
---


## Finding

DESIGN `[topology.tiers]` says that where two cells leave a vertex along a common tangent direction (the body's tangency), "tier 3 reads the side one order down: the body is legal there only where that reading decides it (the tangency is jet-determinate), and the side is kept as a fact ... of the vertex (a **tied vertex**)". Among those tangencies it lists "**an edge and a face at a vertex:** the edge leaves along a ray in the face's tangent plane, inside its corner".

Tier 3 reads only the case where the ray is one of the face's edges (two edges along one ray). `crates/topo/src/tied_vertex.rs:53` (on `embedgate/gate`) says: "a ray one side leaves along inside another face's corner rather than along its edge: a face tangent at the vertex to another's edge is not a pair of sides, and no row reaches it." So such a tangency keeps no fact, and a body whose edge there is jet-indeterminate is not refused by tier 3.

Witness: the blade body, `crates/step-import/tests/an_edge_back_within_the_band_of_a_face_it_left.rs` on `embedgate/pinned-two-face-pair`. A quartic edge leaves the origin tangent to the floor face's interior. Tier 3 keeps no tie there, which the implementer checked.

## Why it matters

The at-rest gate's order-two reading of an edge tangent to a separator at a shared vertex (`[ev]` PR 9753) is held to tier 3's tie where two edges leave along one ray. For the edge-in-a-corner case it stands on its signs and depth alone until this row lands ("Where tier 3 holds no fact, the two readings are the only ones"). Once tier 3 keeps the fact, the gate's reading is held to it as to a tie. Meanwhile a blade that is jet-indeterminate only at the vertex, and clear of the band elsewhere, is refused by neither tier 3 nor the gate.

## Fix

Tier 3 reads an edge tangent to a face inside the face's corner at a vertex: it decides the edge's bend off the face's tangent plane at the edge's reach, past the band, and keeps it as a vertex fact; a jet-indeterminate one refuses. Check whether one row also covers DESIGN's fourth kind ("two faces at a vertex", the unread sector, `ff72690c3de`).

## Raised to P1 (2026-12-22)

A no-tie edge lying within 0.0001 ε of a face for 3 m from the shared vertex is certified by a prototype of the gate's order-two reading, and nothing else refuses it (the implementer's flat-hugger probe on `embedgate/pinned-two-face-pair`). With a tie present, tier 3 refuses the same hug (`TiedVertexUnread`). Fork 3 (`[ev]` PR 9753) makes the gate refuse such a pair, naming the vertex, until this row lands, and then hold the reading to the fact kept here. The reading is the tie's (`read_tie`'s two bounds at the edge's reach), with the second edge's curvature replaced by the face's normal curvature along the ray. DESIGN's fourth kind of body's tangency, two faces at a vertex (the unread sector), fails closed by the same rule.
