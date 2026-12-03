---
id: a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair
kind: issue
title: Tier 3's tied vertex reads pairs of edges only: an edge leaving a vertex tangent into another face's corner, and two edges that coincide to second order and part at third, are read by nothing
status: open
opened: 2026-12-03
priority: P3
cost: M
---


## What

Found by `embedcorner/tied-vertex` (PR 8097), its stated residue.
`crates/topo/src/tied_vertex.rs` (`tied_vertex_errors`) reads a tied
vertex as a pair of half-edges leaving it along one ray. Two shapes
`[topology.tiers]`'s "two faces' corners leave it along one ray" could
also name are read by nothing:

- **An edge leaving a vertex tangent into another face's corner**: a
  face `F` whose tangent plane at `v` holds the ray an edge `e` of
  another face leaves along, with the ray inside `F`'s corner rather
  than on its edge. No pair of sides ties, so no fact is kept and
  nothing refuses; whether `e` bends into `F`'s material or away is a
  second-order fact tier 3 does not decide. No measured body reaches it:
  the topo and sweep suites' traces (PR 8097's body) found every tie as
  a pair of edges.
- **Two edges that coincide to second order and part at third**: their
  parting reads zero in the band over the shorter side
  (`TieUnread::Alike`), which tier 3 leaves to the census as two
  coincident edges. The census reads no contact between two edges that
  share their vertex, so a pair that runs together and then parts is
  read by neither.

## The shape to give

The first: read each edge leaving `v` against each other face's corner
at `v` whose tangent plane holds it, one order down
(`geom_brep::enters_material_order2` is the edge-against-plane reading).
The second: decide whether a pair whose second order reads zero
coincides along the shorter side (the census's overlap) or parts later
(a third-order tie, refused typed until a reading exists).
