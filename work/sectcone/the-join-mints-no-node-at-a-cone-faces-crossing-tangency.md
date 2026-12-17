---
id: the-join-mints-no-node-at-a-cone-faces-crossing-tangency
kind: issue
title: The join mints no node at a crossing tangency on a cone face, so a rod crossing-tangent to a cone body refuses at the chord join as an abort
status: open
opened: 2026-12-17
priority: P1
cost: M
---


Filed from `the-r3-march-ends-no-branch-at-a-crossing-tangency` (branch `sectcone/crossing-tangency`), the join's side of that row.

The carry now marches a cone pair's crossing tangency: the ℝ³ march ends each arc in a cube about the tangency system's Krawczyk zero (`crates/geom-brep/src/ssi/crossing.rs` `tangency_in`, `ssi.rs` `crossing_cube`), and limb 3 claims that cube (`ssi/certify.rs` `cube_ends`). The join does not read the node. `topo` `boolean/node.rs` `mint_nodes` mints nodes on cylinder walls only (`is_wall`), so at a crossing on a cone face no vertex stands at the node. The chord join then refuses the arcs ending there, `JoinError::SectionInvariant { what: "a carried chord would cross its component's seat" }` (`chord_join.rs` ~3424), which `JoinError::refusal` reads as an abort.

Pinned by `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`: a rod of radius `0.2` tangent from inside to the side of the cone of base radius `1` and apex `(0, 2, 0)` at `(0.5, 1, 0)`. All six runs (∪, ∩, ∖, both orders) refuse that way. Before the march carried the crossing, the same pose refused earlier, at the carry (`NoCarrier::ConeNode`, a limit).

The work: the node pass reads a cone face's crossing node as it reads a wall pair's. That is the same widening of `mint_nodes` past `is_wall` that `the-join-reads-no-cone-apex-node-that-the-carry-marches` needs for the apex. A crossing lies inside both faces, so it needs no placement at a face's own apex. Until then, a node on a face pair the pass does not read could refuse as `BooleanError::NodeUnbuilt` (a limit) before the chord join, not as an abort.
