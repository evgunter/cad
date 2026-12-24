---
id: a-crossing-near-a-cone-faces-rim-refuses-at-the-minted-edges-description
kind: issue
title: A crossing tangency near a cone face's rim refuses at a minted edge's end-endpoint description, so the node pass's build stops short of the rim
status: open
opened: 2026-12-22
priority: P2
cost: M
---


Filed from `the-join-mints-no-node-at-a-cone-faces-crossing-tangency` (branch `sectcone/crossing-node`, PR 9749's second review), a narrowing of that row.

The node pass mints a cone face's crossing tangency inside both faces (`topo` `boolean/node.rs` `mint_nodes`, `NodePair::Cone`). Close to a face's rim the build does not reach a body. The pose: `K` (apex `(0, 2, 0)`, base radius `1` at `y = 0`, half-angle `atan ½`, its seam on `−z`) and a rod of radius `0.2` along `z`, half-length `1`, tangent to `K`'s side from inside at axial distance `2 − 10⁻³` from the apex, `(0.9995, 10⁻³, 0)`, `10⁻³` inside `K`'s base rim; the rod runs past the base plane. Every run refuses:

- default ε (1e-9): `Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, … })))` on the check `EndpointEnd` (sample 8). With `K` first, `ResidualExceeded`, margin `1.54e-8` (past the band's `1e-8`); with `K` second, `Escalated` at `carrier_endpoint_end`, margin `1.09e-9` (in band). The second is a chord carried from the section, and refuses as `JoinError::Escalated` on `CertifyRead::EndpointEnd` with that same margin, which is a refusal by its margin. Hosted probe 51081677825, all six runs, on the branch with main `7ee36845e52` merged. On the head before that merge the second review read `rod ∖ K` as `ResidualExceeded` too (margin `1.55e-8`).
- 1e-6: `CurvedPierceEscalated { conic_quadric_sub_side }`, `K`'s base rim against the rod's wall, naming `K`'s operand (probe 51081684857).
- 1e-12: `Escalated { ruling_tangency }` in the section (probe 51081691125), as `a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band` reads elsewhere.

None is a kernel invariant by `op_census::kernel_invariant`. Pinned by `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs` `a_rod_crossing_near_the_cones_base_rim_refuses_in_every_order`, per ε as above.

Which minted edge fails is not settled: the refusal names an edge with no key yet, at its end endpoint. The minted node stands at the ruling sweep's listed point, which the march's node cube held to under `2·10⁻³` of the band in the poses PR 9749 measured, none of them near a rim; here the crossing lies `10⁻³` from the base rim, which the rod's wall also crosses. The work: find the edge and the two points its end-endpoint check reads (the node's listed point, a rim pierce, or the march's arc end), say why they part by more than the band near the rim, and fix that reading or refuse it before the mint. Closer to the rim the pierce refuses first: on the rim, or `10⁻⁶` from it, every run refuses `CurvedPierceEscalated { conic_quadric_sub_side }` (the second review's scan), and no measured pose reaches `NodeUnbuilt { UntaggedBoundary }` for a cone node.
