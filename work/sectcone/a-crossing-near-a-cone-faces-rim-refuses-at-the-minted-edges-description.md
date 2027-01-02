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

- default ε (1e-9): `Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, … })))` on the check `EndpointEnd` (sample 8). With `K` first, `ResidualExceeded`, margin `1.54e-8` (past the band's `1e-8`); with `K` second, `Escalated` at `carrier_endpoint_end`, margin `1.09e-9` (in band). Both are chords carried from the section, and both stand as the kernel's fault. Hosted probe 51081677825, all six runs, on the branch with main `7ee36845e52` merged. On the head before that merge the second review read `rod ∖ K` as `ResidualExceeded` too (margin `1.55e-8`).
- 1e-6: `CurvedPierceEscalated { conic_quadric_sub_side }`, `K`'s base rim against the rod's wall, naming `K`'s operand (probe 51081684857).
- 1e-12: `Escalated { ruling_tangency }` in the section (probe 51081691125), as `a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band` reads elsewhere.

None is a kernel invariant by `op_census::kernel_invariant`. Pinned by `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs` `a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band`, per ε as above.

**The cause** (2026-12-24, traced at the chord's mint): the edge is a chord of the marched section between a rim's crossing and the rod's, and **the marched curve is off the section, across itself**. The vertex is right to `8·10⁻¹⁴`; the chord's end is the vertex's foot on the curve, to `10⁻¹⁷` along it; and the curve stands `1.5·10⁻⁸` away there. It lies within `2·10⁻¹⁰` of the cone and of the rod, which is all that the march's refinement asks (the certificate's limb 2, against each surface): where the two walls cross at a sine of `6·10⁻³`, as they do at that vertex, that much off each is many times it off the curve they meet in. The miss follows the march and not the input, and a smaller ε does not always shrink it (`K` first: `1.54·10⁻⁸` at 1e-9, `1.46·10⁻⁹` at 1e-10; `K` second: `1.09·10⁻⁹`, then `1.98·10⁻⁹`), so no tolerance is offered. The rod `2·10⁻³` past the rim refuses the same way.

The minted node stands at the ruling sweep's listed point, which the march's node cube held to under `2·10⁻³` of the band in the poses PR 9749 measured, none of them near a rim; here the crossing lies `10⁻³` from the base rim, which the rod's wall also crosses. The work is `work/ssiedge/d4-placement-carrier-to-locus-within-eps.md`'s, which holds the figures: how far off the curve itself a marched carrier may stand. Closer to the rim the pierce refuses first: on the rim, or `10⁻⁶` from it, every run refuses `CurvedPierceEscalated { conic_quadric_sub_side }` (the second review's scan), and no measured pose reaches `NodeUnbuilt { UntaggedBoundary }` for a cone node.

**2026-12-27, PR 11224: the default ε builds.** A marched branch's samples are now halved until the cubic through them follows the section between them, so the carrier stands on the section where the walls are nearly tangent. At 1e-9 all six runs build, inside the rim and past it, and the row holds them to the tiers, the volume and the points. Its nearest points to the node are waived, since no point there stands clear of both solids with a rim `10⁻³` away. What is left of this row is `1e-6` (the rim's pierce) and the least ε (the ruling's tangency), which answer as above.
