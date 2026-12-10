---
id: four-node-refusals-no-row-reaches
kind: issue
title: Four of a node's named refusals have no row that reaches them: CurvedNeighbour, TangentNeighbour, TwoVertices, ContactsPastNode
status: open
opened: 2026-12-10
priority: P3
cost: E
---


Found by review 1 of PR 8825 (TANG U2d, branch `tang/pinch-u2d-star`),
N7. U2d replaced `NodeWhy::OnBoundary` with named reasons for what
still refuses at a node (the amended U2 line on
`pinch-carrying-machinery-valence-4`). Rows reach `Corner` (a half rod,
`rim_star_nodes::a_corner_at_a_node_refuses_by_name`), `CoplanarCaps`,
`EdgesInOneSector`, `UntaggedBoundary` and `EdgeAlongBranch`. No row
reaches these four:

- `CurvedNeighbour`: a face round the vertex at the node that is
  neither a face of the wall nor a plane (`vtxfac::read_site`). A
  candidate pose: a rod about `z` filleted or ended in a dome whose rim
  passes the node.
- `TangentNeighbour`: a plane cap in the walls' tangent plane, the rim
  wedge read Zero (`vtxfac::read_site`, `bool_node_rim_wedge`).
- `TwoVertices`: two vertices of one operand at one node
  (`node::claims`), as where an operand already touches itself there.
- `ContactsPastNode`: a claimed vertex whose contacts reach a face of
  the other operand that is none of the node's, or a vertex the sweep
  did not tag at that node (`node::claims`).

Done when a row reaches each, or each is shown unreachable and retires.

