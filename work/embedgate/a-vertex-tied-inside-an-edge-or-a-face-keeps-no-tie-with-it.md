---
id: a-vertex-tied-inside-an-edge-or-a-face-keeps-no-tie-with-it
kind: issue
title: A vertex a record ties inside an edge or a face keeps no tie with that edge or face
status: open
opened: 2026-12-24
priority: P2
---


## Finding

Tier 3′ reads the sides at two vertices a contact record makes one (`tied_vertex::ties_across`, `crates/topo/src/tied_vertex.rs`). A record may also tie a vertex to a point inside an edge or a planar face (`RecordTies::on_edges`, `on_faces`), and the question reads that point as the vertex too. A side that leaves the vertex along the edge, or along the face, is a tangency of the body there, and tier 3′ keeps no fact of it, so a reading held to one refuses. The same goes for two edges a record ties at a point inside both (`RecordTies::meetings`), which `embedgate/tangent-tie` is taking.

It is fail-closed: no body is certified wrongly.

## Fix

Read the two ways along the edge from the vertex's foot as sides of their own, against each side at the vertex. For a face, read the side as `edge_in_corner` reads an edge along a face at one vertex.
