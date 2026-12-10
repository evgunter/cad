---
id: a-rim-through-a-node-whose-cap-the-partner-wall-crosses-is-unbuilt
kind: issue
title: design - a rim through a node whose cap the partner wall crosses (a bore's square mouth, a rod's foot on a plate) is not built
status: closed
opened: 2026-11-30
priority: P1
closed: 2026-12-09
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

**An edge lying in the partner's cap.** An edge of one operand that the sweep reads as lying in the partner's cap plane is *on*, neither in nor out. An example is a rod's seam as extruded, which is the trace itself at the square mouth and the foot. The sweep's line lane already decides that both of the edge's ends lie on the plane; that decision is kept, so a line at the node has three answers: one side, the other, or lying. The fan folds an *on* edge by the kernel's rule for an edge on the partner's bound (`sectors::fold_on_bound`): it joins the inside run unless both its neighbours are outside. The germ along it is named by that edge (`Locus::OnEdge`), as every other vertex site already names such a germ. So the trace in the result is the seam's own piece, and every op answers as the at-rest table below does with the seams off. Where both operands then have a vertex at the node, the vertex–vertex record the sweep writes is carried, as at a node elsewhere. An edge lying along a *branch* (`EdgeAlongBranch`) reads the same way but is not built here: it lies on a curved wall, which is a different lane, and it must first be told apart from an edge merely tangent to a branch. It keeps its refusal.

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

**At rest.** Per node, with the partner rod through. A *tied* corner is one where a rim half and the trace leave along one ray: tier 3's tied vertex, decided because the curvatures differ by the sector term. Where the result touches itself or two of its solids touch at the node, the op knows the vertices there to be one point, so they share a point key (DESIGN.md, the finished body: "two vertices it knows to be one point share a point key, and any other touch is its contact record"); no record names the touch where only one operand has a vertex at the node, and the sweep's vertex–vertex contact is carried as one where both do (`work/heldrecords/a-node-touch-is-recorded-by-whether-both-operands-have-a-vertex-there.md`); the join takes no vertex that shares its key (`boolean/edge_join.rs`), so the trace's two halves stay two edges.

| op | square mouth | rod's foot on a plate |
|---|---|---|
| rimmed ∪ rod | one solid touching itself: the arcs' corner and the trace's, valence 2 each, on one point key | one solid, valence 4 |
| rimmed ∩ rod | two solids, valence 3 each, tied, on one point key | one solid, valence 6, two tied corners |
| rimmed ∖ rod | one solid, valence 4 | two solids: the post's arcs' corner and the plate's trace's, valence 2 each, on one point key |
| rod ∖ rimmed | one solid, valence 6, two tied corners | two solids, valence 3 each, tied, on one point key |

Two rims with opposite gaps: ∪ is two solids with an edge–edge record per node, ∩ is Empty, and each ∖ returns its operand.

**What this changes, and what it leaves.**
- Tier 3 does not change. DESIGN.md and the README pages do not change.
- Tier 3′: the self-touch and the two-solid touches sit at U1's census frontier. They are built, and census rows are filed, as U2b did for the rod in a bore.
- What `OnBoundary` keeps is named on `pinch-carrying-machinery-valence-4` (the U2 design's last line). `GermOnNode` is untouched.

**Done when** the star reading is built and the class's poses (the three above, the steep rod end, the steep foot, and the mouth against a foot) answer every op as the table says. Each refusal that remains carries its own named reason.

## Closed (2026-12-09, branch `tang/pinch-u2d-star`)

The star reading is built (`boolean/vtxfac.rs`: `read_site`,
`site_fan`, `fan_runs`, `rim_half_in_cap`, `caps_line_into`,
`mint_node`), and with the seams off the nodes every pose of the class
answers every operation in both orders, as built and re-posed, at the
closed forms (`crates/sweep/tests/rim_star_nodes.rs`). With a seam at
the node beside a rim the class refuses `EdgesInOneSector`, carried on
`a-nodes-edges-in-one-sector-refusal-has-no-row-that-reaches-it` (P1). The square mouth, the foot,
the steep end and the steep foot each against a rod through and capped
either side; two rims with opposite gaps; the mouth against a foot and
against an obliquely capped rod. Measured on main first: all 180 cells
refused `NodeUnbuilt(OnBoundary)`.

The table above was re-read against the code before it was pinned: the
designers' "vertex–edge record" assumed the join takes the trace's
valence-2 vertex, which the ratified convention forbids (Ev, PR 4057;
DESIGN.md, the finished body). The two-solid results' tier 3′ answers
the cross-solid frontier, filed on
`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`.
What still refuses at a node is named on
`pinch-carrying-machinery-valence-4` ("Built: U2d").
