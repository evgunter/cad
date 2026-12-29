---
id: a-ring-out-and-back-a-few-angstroms-long-refuses-its-winding
kind: issue
title: a hole of no area in a cylinder's wall, out along an edge and back, is refused by the mesher as an unresolved winding where it is a few ångströms long
status: open
opened: 2026-12-29
priority: P3
cost: S
---

## What

`a_ring_in_a_wall_is_measured_and_meshes`
(`crates/sweep/tests/a_block_edge_ending_at_a_cones_wall_beside_its_rim.rs`) cuts a block
from a drum whose edge is a short chord of the wall, which leaves a ring out along the chord
and back. At ε 1.37e-12 the chord of `300ε`, 4.1e-10 m, refuses `mesh::tessellate` with
`UnresolvedWinding`: the ring's corners stand 1.8e-17 off a line, and the allowance is
1.9e-15. The same ring 3e-7 m long, and the chord of `√(3ε)` at every ε, mesh.

The body is sound (tier 3′, and its closed-form volume). The refusal is typed.

## What closes it

A loop that walks each of its edges out and back has no winding to read, by its vertices'
points alone, as `flat_loops` in `crates/topo/src/props.rs` leaves such a ring out of the
face's measure (`runs_out_and_back`).
