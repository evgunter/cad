---
id: the-r3-march-ends-no-branch-at-a-crossing-tangency
kind: issue
title: The ℝ³ march ends no branch at a cone pair's crossing tangency, so its section still refuses ConeNode
status: closed
opened: 2026-12-17
priority: P1
cost: H
branch: sectcone/crossing-tangency
pr: 9559
closed: 2026-12-17
---


Split from `the-r3-march-ends-no-branch-at-a-cone-node` when its apex half landed (PR 9527, 2026-12-17).

A cone pair whose section lists a crossing tangency (`ruling::Crossing`) still refuses its carry `CarryRefusal::Unminted(NoCarrier::ConeNode)`. PR 9527 built the ℝ³ march's node exit (`march::NodeExit`), the certificate's node end (`certify::apex_ends`, `ChainEnd::Node`, `NodeCubes`) and the grade climb for the apex node, whose box is the apex's closed form, claimed by `enclose::apex_alone`. A crossing tangency's node is not a closed form: it is a Krawczyk zero of the pair's tangency, so its cube needs its own claim (that it is the cube's only tangency, and a node rather than a touch), and the march's exit and the certificate's end need to take a cube that is not centred on a known point. The parent row's body, kept on that closed item, records what the apex half pinned and its limits (`a-narrow-oblique-cone-against-a-wall-exhausts-its-node-grades-at-the-widest-band`).

## Built on `sectcone/crossing-tangency`

A cone pair's crossing tangency is carried. Its cube's claim is a Krawczyk proof on the pair's tangency system (`crates/geom-brep/src/ssi/crossing.rs`). Each of a cone, a cylinder and a sphere is a quadric `qᵀMq + k` (`crossing.rs` `Quadric`, `c|q|² − s(â·q)² + k`). The system in the point and the multiplier is `M_G q_G − λ M_F q_F = 0`, `F = 0`. Over a box where `F`'s gradient stands off zero, `λ` is enclosed by `(M_G q_G)·(M_F q_F)/|M_F q_F|²`, so every tangency in the box is a zero of the system in the box widened by that range. A zero proved alone is then the box's only tangency. The partner's value there is decided Zero on its greatest magnitude (`ssi_crossing_on_partner`); a claim reads it off the partner only where its least magnitude is decided off zero (`ssi_crossing_off_partner`), and otherwise refuses it undecided. The sign of `bᵀ adj(M_G − λM_F) b` reads a node (negative: the partner's form indefinite on the tangent plane) or a touch.
- **March.** `ssi::march_cone_ruled` takes the section's listed crossings. `crossing_cube` reads the claim about each one at the apex's reach (`node_cube_half`), halving down to the seed floor, and centres the march's cube on the zero's box; the march claims nothing, the certificate's cube is the claim. A crossing whose claim reads a touch refuses `SsiError::NodeTouches` (a defect: the section listed it as a crossing); one read no node at the floor refuses `SsiError::NodeUnisolated`, naming the narrowest reading (`ssi::CrossingRefusal`). The march's `NodeExit` ends arcs there as it does at the apex, and refuses a seed inside the certificate's widest cube (`NodeCube::guard`) as `SeedInNode`.
- **Limb 3.** `certify::cube_ends` (was `apex_ends`) ends a chain at a crossing where the claim reads a node about the carrier's end, and halves the cube while it still holds the end link and the zero's box. Its refusal is `NodeUnclaimed`, which now names its node, `CubeNode::Apex` or `CubeNode::Crossing`.
- **Carry.** `pair_section.rs` no longer refuses `NoCarrier::ConeNode`, and the variant is gone.

Witnesses: `cone_pair_section.rs` carries five crossing poses in both orders: the graze, the lobes, the lobes moved off the frame, a rod at 60°, and a narrow cone, a cone pair's crossing. There are unit rows for the claim (`ssi::crossing`), the march's cube (`crossing_cube_tests`) and the certificate's end (`node_cube_rows`).

Left out, filed:
- The join mints no node on a cone face, so the boolean refuses at the chord join (`the-join-mints-no-node-at-a-cone-faces-crossing-tangency`, pinned by sweep `a_rod_crossing_a_cones_side_at_a_tangency.rs`).
- A sphere's tangency beside a crossing still refuses at the pose (`a-cone-sphere-tangency-beside-a-crossing-refuses-at-the-pose`).
- At ε 1e-6 the narrow cone's section escalates `ruling_tangency` before any march; the row pins that refusal there (`a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band`).
- At ε 1e-12 the debug coverage check runs out of cells beside the 60° rod's crossing, so the row skips that pose there (`the-debug-coverage-runs-out-of-cells-beside-a-crossing-near-the-generator-at-1e-12`).
