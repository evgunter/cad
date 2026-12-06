---
id: a-rim-through-a-node-whose-cap-the-partner-wall-crosses-is-unbuilt
kind: issue
title: design - a rim through a node whose cap the partner wall crosses (a bore's square mouth, a rod's foot on a plate) is not built
status: open
opened: 2026-11-30
priority: P1
design: true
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

**Done when** a design for germs in a rim's cap at a node is weighed
and approved, these three poses build or record their touch, and
`OnBoundary`'s remaining reach is the edge along a branch alone
(`a-nodes-edge-along-a-branch-refusal-has-no-row-that-reaches-it`).
