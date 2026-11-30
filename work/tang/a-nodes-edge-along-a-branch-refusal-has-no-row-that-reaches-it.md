---
id: a-nodes-edge-along-a-branch-refusal-has-no-row-that-reaches-it
kind: issue
title: NodeUnbuilt(EdgeAlongBranch), the node pass's refusal of an operand edge leaving a node along a section ellipse, has no row that reaches it
status: open
opened: 2026-11-30
priority: P3
cost: E
---


Found by TANG U2b (branch `tang/pinch-u2b-node-split`).

**What.** Where an operand's vertex stands at a node of an equal
cylinder pair, the node pass reads each edge leaving the vertex into
one of the node's four sectors, by its direction's side of the two
tangent lines (`crates/topo/src/boolean/vtxfac.rs`, `read_fan`, the
`bool_node_edge_sector` decision). An edge whose direction reads Zero
against a line leaves along a branch of the section, and refuses
`NodeUnbuilt { why: NodeWhy::EdgeAlongBranch(_) }`
(`crates/topo/src/boolean/mod.rs`, `NodeWhy`); in band it escalates
`Coincide::Sectors`. The approved design names the refusal
(`pinch-carrying-machinery-valence-4`, "An edge lying along a branch
has one factor identically zero and refuses typed").

**The gap.** No test reaches either arm. The message is held by
`editor-core`'s `refusal_concision` row alone. A seam through a node
reads `±√½` against both lines at right angles and `sin(θ/2)`,
`cos(θ/2)` at an angle `θ`, so the pipe cross's rows decide every read
far from Zero.

**What reaches it.** A wall face one of whose edges is an arc of the
section ellipse itself, ending at the node, beside a seam through the
node that the sweep tags: the result of an earlier boolean against a
cylinder of the same radius on the same axis as the second operand's
(`rod_z ∖ rod_y`, then that body against a `rod_y` again). The crossing
layer reads a conic lying in a bisector plane as no factored crossing
(`factored_crossing`, `ConicPlaneMeet::InPlane`), so whether the tagged
seam vertex's fan holds the arc, and which refusal the pose ends on,
is not measured. A second candidate is a pair at a small angle, where
`sin(θ/2)·r` falls into the band and the seam itself reads along the
`â₁ + â₂` line.

**What a fix owes.** One row for each arm that a pose reaches, or the
statement that none does, with the reading that shows it.
