---
id: a-rim-through-a-node-whose-cap-the-partner-wall-crosses-is-unbuilt
kind: issue
title: design - a rim through a node whose cap the partner wall crosses (a bore's square mouth, a rod's foot on a plate) is not built
status: open
opened: 2026-11-30
priority: P1
---


Filed by TANG U2c's fix pass (PR 7906), on review 1's m3. The approved
U2 design (`pinch-carrying-machinery-valence-4`, "Ev's decision on U2")
says `NodeWhy::OnBoundary` retires across U2. U2c is U2's last unit and
it does not: these rims through a node still refuse it, and nothing
else schedules them.

**What builds, and the rule.** A rim through a node builds where the
partner's wall keeps out of the rim's cap, so that the cap meets that
wall at the node alone (`crates/topo/src/boolean/vtxfac.rs`,
`rim_clear`): a rod's square end, and a bore's mouth cut steeper than
the section's ellipses. The fan is then one-sided and the rays beyond
the rim mint no germ, which is all the design's U2c line asks.

**What does not.**

- *A bore's square mouth.* A brick `[−3,3]² × [0,3]` less a unit rod
  about `z`, against a unit rod about `y` through the origin: the mouth
  circle passes through both nodes `±x̂`. Along the mouth the rod's wall
  lies on the bore's material side, so it cuts the brick's face in a
  curve tangent to the mouth at each node. Two more germs leave the
  node, in the cap, tied with the rim's two halves to second order.
  Every operation, both orders, both poses: `NodeUnbuilt(OnBoundary)`
  naming the bore.
- *A rod's foot on a plate.* A plate `[−3,3]² × [−3,0]` joined to a unit
  rod over `[0,3]`, against the same rod about `y`: the foot circle is a
  reflex rim through both nodes, and the plate runs on under the node.
  The same refusal, naming the post.
- *Two rims with opposite gaps.* The steep-mouthed bore (a brick with a
  face at `z = 2y`, less the rod about `z`) against a rod about `y`
  capped at the origin on the far side from the mouth: no ray is left to
  both walls and the parts touch at the nodes alone. The same refusal,
  naming the first operand.

Pinned by
`bisector_nodes::a_bores_square_mouth_and_a_rods_foot_through_the_nodes_refuse_typed`
and `bisector_nodes::a_bores_steep_mouth_through_the_nodes_builds`
(`crates/sweep/tests/bisector_nodes.rs`).

**Why it is a design question.** Germs lying in the cap, tangent to the
rim at the node, are beyond "the one-sided fan; a germ whose gap holds
no face gets no strut": their order against the rim's halves is a
second-order read (the cap's section conic against the rim), and the
reflex foot's material is a union at the rim and not an intersection.
The third pose is a touch at a point with no crossing, which wants a
contact record and no node.

## The design (decided by Ev, PR 8818, 2026-12-09)

**What the node reads.** It reads each operand's vertex as a star: the edges leaving the node and the face corners between them.
- An edge in the walls' common tangent plane takes its class against the partner's material from its sector. This is `bool_node_edge_sector`, the read the node pass already makes.
- A face corner leaving the tangent plane takes its class from which side of that plane its inside lies on. For a cap this is `bool_node_rim_wedge` with the wall's sense.
- A rim's material is its two faces' sides, joined by "and" where the rim is convex and by "or" where it is reflex.

**Germs.** A germ is minted wherever the class changes. Each germ is the section of one face pair through the node:
- wall × wall gives the four rays;
- cap × partner wall gives the trace of the partner's wall in the cap, which leaves tangent to the rim half and stands beside it;
- cap × cap gives the caps' line.

**Runs.** Runs are read off those class changes round each fan.

**No new numeric read.** The trace lies in the cap exactly when the partner's wall is inside the rimmed wall's material along the rim, XOR the rim is reflex. That is the sector sign and the rim-wedge read, both already decided. `rim_clear`, the reflex-rim refusal and the "no two germs" refusal retire.

**A point touch.** No class change round either star means no section passes through the node, so the node is a point touch (C7, "a touch at an isolated point ... a record, or nothing"):
- the pass mints nothing, and the sweep's rim splits join away;
- ∪ records one C3 edge–edge point touch of the two rims per node, citing the node's reads;
- ∩ is Empty;
- ∖ returns its operand.

The test for a touch is that no germ is left, not that no ray is common. A rod capped obliquely against the square mouth shares no ray, yet both caps are crossed.

**The class.** Rims are convex or reflex, and caps are clear or crossed.
- The square mouth is crossed and convex.
- The rod's foot on a plate is crossed and reflex.
- Two poses refuse on main as well:
  - a rod's end cut steeper than the ellipses (crossed, convex);
  - a rod standing on a steep slab (clear, reflex).
- Near the node the mouth and the foot are complements, so their op tables swap.

**At rest.** Per node, with the partner rod through. A *tied* corner is one where a rim half and the trace leave along one ray: tier 3's tied vertex, decided because the curvatures differ by the sector term. A trace line whose two halves are a solid's only edges at the node is joined across it (maximal edges).

| op | square mouth | rod's foot on a plate |
|---|---|---|
| rimmed ∪ rod | one solid touching itself; the arcs' valence-2 vertex lies on the trace line, which runs through; a vertex–edge self-touch record | one solid, valence 4 |
| rimmed ∩ rod | two solids, valence 3 each, tied, on one point key; point record | one solid, valence 6, two tied corners |
| rimmed ∖ rod | one solid, valence 4 | two solids; one solid's valence-2 corner lies on the other's trace line; vertex–edge record |
| rod ∖ rimmed | one solid, valence 6, two tied corners | two solids, valence 3 each, tied; point record |

Two rims with opposite gaps: ∪ is two solids with an edge–edge record per node, ∩ is Empty, and each ∖ returns its operand.

**What this changes, and what it leaves.**
- Tier 3 does not change. DESIGN.md and the README pages do not change.
- Tier 3′: the self-touch and the two-solid touches sit at U1's census frontier. They are built, and census rows are filed, as U2b did for the rod in a bore.
- What `OnBoundary` keeps is named on `pinch-carrying-machinery-valence-4` (the U2 design's last line). `GermOnNode` is untouched.

**Done when** the star reading is built and the class's poses (the three above, the steep rod end, the steep foot, and the mouth against a foot) answer every op as the table says. Each refusal that remains carries its own named reason.
