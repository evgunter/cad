---
id: the-join-mints-no-node-at-a-cone-faces-crossing-tangency
kind: issue
title: The join mints no node at a crossing tangency on a cone face, so a rod crossing-tangent to a cone body refuses NodeUnbuilt
status: dispatched
opened: 2026-12-17
priority: P1
cost: M
branch: sectcone/crossing-node
---


Filed from `the-r3-march-ends-no-branch-at-a-crossing-tangency` (branch `sectcone/crossing-tangency`), the join's side of that row.

The carry now marches a cone pair's crossing tangency: the ℝ³ march ends each arc in a cube about the tangency system's Krawczyk zero (`crates/geom-brep/src/ssi/crossing.rs` `tangency_in`, `ssi.rs` `crossing_cube`), and limb 3 claims that cube (`ssi/certify.rs` `cube_ends`). The join does not read the node. `topo` `boolean/node.rs` `mint_nodes` mints nodes on cylinder walls only (`is_wall`), so at a crossing on a cone face no vertex stands at the node. The chord join then refuses the arcs ending there, `JoinError::SectionInvariant { what: "a carried chord would cross its component's seat" }` (`chord_join.rs` ~3424), which `JoinError::refusal` reads as an abort.

Before the march carried the crossing, the same pose refused earlier, at the carry (`NoCarrier::ConeNode`, a limit). The PR's first head let it through to the chord join's abort.

**Now (PR 9559's fix pass).** `mint_nodes` reads each cone face's crossing against a cylinder, cone or sphere face of the other operand (`ConeStance::Sheets`, the held section's listed crossings) and, where the node lies inside both faces, refuses `BooleanError::NodeUnbuilt { why: NodeWhy::ConeCrossing }`, a limit, before the chord join. Pinned by `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs` (`a_rod_crossing_a_cones_side_refuses_its_node_unbuilt_in_every_order`): a rod of radius `0.2` tangent from inside to the side of the cone of base radius `1` and apex `(0, 2, 0)` at `(0.5, 1, 0)`; all six runs (∪, ∩, ∖, both orders) refuse that limit, and none is a kernel invariant (`op_census::kernel_invariant`).

The work: the node pass reads a cone face's crossing node as it reads a wall pair's. That is the same widening of `mint_nodes` past `is_wall` that `the-join-reads-no-cone-apex-node-that-the-carry-marches` needs for the apex. A crossing lies inside both faces, so it needs no placement at a face's own apex. Building the node retires `NodeWhy::ConeCrossing` and turns the sweep row into a build.
