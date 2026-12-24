---
id: a-vertex-tied-inside-an-edge-or-a-face-keeps-no-tie-with-it
kind: issue
title: A vertex a record ties inside a face keeps no tie with that face
status: open
opened: 2026-12-24
priority: P2
---


## Finding

Tier 3′ reads the sides at two vertices a contact record makes one (`tied_vertex::ties_across`, `crates/topo/src/tied_vertex.rs`). A record may also tie a vertex to a point inside an edge or a planar face (`RecordTies::on_edges`, `on_faces`), and the question reads that point as the vertex too. A side that leaves the vertex along the edge, or along the face, is a tangency of the body there, and tier 3′ keeps no fact of it, so a reading held to one refuses. The same goes for two edges a record ties at a point inside both (`RecordTies::meetings`), which `embedgate/tangent-tie` is taking.

It is fail-closed: no body is certified wrongly.

## Fix

Read the two ways along the edge from the vertex's foot as sides of their own, against each side at the vertex. For a face, read the side as `edge_in_corner` reads an edge along a face at one vertex.

## The edge half is read (2026-12-24)

`tied_vertex::ties_at_feet` reads the edge's two ways from the vertex's foot against every side at the vertex's class, and against the ways along any other edge the class rests inside. Each way runs to the next cut on its edge. The foot is a point of the edge, the distance to it is measured by value and counted once against the parting, and an undecided reading keeps no tie. The question names the ways by the pieces it cuts the edge into (`clearance::boundary_of`), and a tie brought at a vertex stands beside the ones tier 3 keeps there (`injective::Facts::recording`).

**What is left is the face half**: a side that leaves the vertex along a face it rests inside. No body is known to need it.
