---
id: the-join-mints-no-node-at-a-cone-faces-crossing-tangency
kind: issue
title: The join mints no node at a crossing tangency on a cone face, so a rod crossing-tangent to a cone body refuses NodeUnbuilt
status: closed
opened: 2026-12-17
priority: P1
cost: M
branch: sectcone/crossing-node
pr: 9749
closed: 2026-12-22
---


Filed from `the-r3-march-ends-no-branch-at-a-crossing-tangency` (branch `sectcone/crossing-tangency`), the join's side of that row.

The carry now marches a cone pair's crossing tangency: the ℝ³ march ends each arc in a cube about the tangency system's Krawczyk zero (`crates/geom-brep/src/ssi/crossing.rs` `tangency_in`, `ssi.rs` `crossing_cube`), and limb 3 claims that cube (`ssi/certify.rs` `cube_ends`). The join does not read the node. `topo` `boolean/node.rs` `mint_nodes` mints nodes on cylinder walls only (`is_wall`), so at a crossing on a cone face no vertex stands at the node. The chord join then refuses the arcs ending there, `JoinError::SectionInvariant { what: "a carried chord would cross its component's seat" }` (`chord_join.rs` ~3424), which `JoinError::refusal` reads as an abort.

Before the march carried the crossing, the same pose refused earlier, at the carry (`NoCarrier::ConeNode`, a limit). The PR's first head let it through to the chord join's abort.

**Now (PR 9559's fix pass).** `mint_nodes` reads each cone face's crossing against a cylinder, cone or sphere face of the other operand (`ConeStance::Sheets`, the held section's listed crossings) and, where the node lies inside both faces, refuses `BooleanError::NodeUnbuilt { why: NodeWhy::ConeCrossing }`, a limit, before the chord join. Pinned by `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs` (`a_rod_crossing_a_cones_side_refuses_its_node_unbuilt_in_every_order`): a rod of radius `0.2` tangent from inside to the side of the cone of base radius `1` and apex `(0, 2, 0)` at `(0.5, 1, 0)`; all six runs (∪, ∩, ∖, both orders) refuse that limit, and none is a kernel invariant (`op_census::kernel_invariant`).

The work: the node pass reads a cone face's crossing node as it reads a wall pair's. That is the same widening of `mint_nodes` past `is_wall` that `the-join-reads-no-cone-apex-node-that-the-carry-marches` needs for the apex. A crossing lies inside both faces, so it needs no placement at a face's own apex. Building the node retires `NodeWhy::ConeCrossing` and turns the sweep row into a build.

## Built on `sectcone/crossing-node`

The node pass reads a cone face's crossing tangency as it reads an equal wall pair's node. `mint_nodes` (`topo` `boolean/node.rs`) takes every overlapping pair of cylinder, cone and sphere faces (`holds_nodes`) and reads a pair's nodes where its kinds form a node pair (`NodePair`): two walls, every node; a cone face against a cylinder, cone or sphere face, the crossings of a pose on the rulings' sheets (`ConeStance::Sheets`). A node inside both faces takes a ring vertex in each (`vtxfac::mint_node`, `NodeSide::Lone`), its germs the arc ends the value lists. The apex node stays the pierce's (`ConeStance::Node`). A pair the door's table read elsewhere is skipped; an unheld pair a glue door never read is a desync. `NodeWhy::ConeCrossing` is retired, and `NodeUnbuilt`'s sentence names both kinds of node.

The node's sectors are read off the value, so the value now decides them (`geom_brep` `pair_section/cones.rs`): the two lines' turn by the sine `(l₀ × l₁)·n̂` levered at the section's lever (`ruling_crossing_turn`), and the surface on the normal's side in sector 0 by the partner's relative curvature along the sector's middle, as the sagitta `κL²/2` (`ruling_crossing_side`). Each refuses `Escalated` in band and `Unordered` at `Zero`. Both were `sign_within` labels.

The node is minted at the point the section lists, the ruling sweep's. Measured against the march's ends (the Krawczyk zero's cube, geom-brep `cone_pair_section` poses, both orders): at most `1.5e-9` at ε 1e-6 (the 60° rod), `1.3e-13` at 1e-9 (the narrow cone), `1e-15` at 1e-12. That is under `2·10⁻³` of the band everywhere.

Rows: sweep `a_rod_crossing_a_cones_side_at_a_tangency.rs`, eleven rows (since the second fix pass): nine of six runs each, and the narrow cone's two, one order each, of three runs; every build held to a chord-integral oracle (volume, tier 3, point in solid); topo `node::crossing_rows`; geom-brep `cones::crossing_rows`. Left out, filed:
- The crossing on the cone's seam refuses at the seam's touch, before the node pass (`a-cone-seam-through-a-crossing-tangency-touches-the-partner-unsettled`, P2).
- A sphere's crossing refuses `Pinched` at the pose (`a-cone-sphere-tangency-beside-a-crossing-refuses-at-the-pose`, existing).
- The narrow cone less `K` refuses at its shell probe, `PartialConeFace` (`work/inside/point-in-solid-refuses-a-ruled-face-a-spline-bounds.md`, existing). At ε 1e-6 the narrow cone escalates `ruling_tangency` (existing).
- At ε 1e-12 the moved rods and the rod at `π/3` escalate `ruling_tangency` in the section (`a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band`). The rows pin a build or that escalation there.
- A crossing `10⁻³` inside `K`'s base rim refuses at a minted edge's end-endpoint description at the default ε (`a-crossing-near-a-cone-faces-rim-refuses-at-the-minted-edges-description`, P2, second fix pass). Nearer a rim the rim's pierce refuses first, so no measured pose reaches `NodeUnbuilt { UntaggedBoundary }` for a cone node.
