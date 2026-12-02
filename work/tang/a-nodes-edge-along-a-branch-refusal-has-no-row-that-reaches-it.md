---
id: a-nodes-edge-along-a-branch-refusal-has-no-row-that-reaches-it
kind: issue
title: NodeUnbuilt(EdgeAlongBranch)'s in-band arm, a node edge whose direction reads in the band of a tangent line, has no row that reaches it
status: open
opened: 2026-11-30
priority: P3
cost: E
---


Found by TANG U2b (branch `tang/pinch-u2b-node-split`).

**What.** Where an operand's vertex stands at a node of an equal
cylinder pair, the node pass reads each edge leaving the vertex into
one of the node's four sectors, by its direction's side of the two
tangent lines (`crates/topo/src/boolean/vtxfac.rs`, `read_site`, the
`bool_node_edge_sector` decision). An edge whose direction reads Zero
against a line leaves along a branch of the section, and refuses
`NodeUnbuilt { why: NodeWhy::EdgeAlongBranch(_) }`
(`crates/topo/src/boolean/mod.rs`, `NodeWhy`); in band it escalates
`Coincide::Sectors`. The approved design names the refusal
(`pinch-carrying-machinery-valence-4`, "An edge lying along a branch
has one factor identically zero and refuses typed").

**Reached.** The Zero arm is pinned
(`sweep/tests/bisector_nodes.rs`,
`an_edge_along_a_branch_through_a_node_refuses_typed`): a rod cut along
the bisector plane and joined again keeps the cut's ellipse as an edge,
and with its seams through the nodes every operation refuses
`EdgeAlongBranch`, naming the mitred operand (found by PR 7886's first
review).

**The gap.** The in-band arm, `Coincide::Sectors` escalated from
`bool_node_edge_sector`, has no row. It needs an edge at a node whose
direction stands in the band of a tangent line without lying on it: an
ellipse edge of a cut a hair off the bisector plane, or a pair at an
angle small enough that a seam's `sin(θ/2)·r` falls into the band.

**What a fix owes.** A row that reaches it, or the statement that no
pose does, with the reading that shows it.
