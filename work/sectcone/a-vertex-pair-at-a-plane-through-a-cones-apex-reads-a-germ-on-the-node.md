---
id: a-vertex-pair-at-a-plane-through-a-cones-apex-reads-a-germ-on-the-node
kind: issue
title: A box cornered at an 80° cone's apex, its side through the axis, reads a germ at the line pair's node and refuses NodeUnbuilt GermOnNode
status: open
opened: 2026-12-18
priority: P2
cost: M
---


Found by `sectcone/plane-cone-on-the-value` (U3, PR body).

## What

sweep `a_cone_apex_meets_a_vertex::a_box_whose_side_holds_the_80_degree_wrap_seam_refuses_typed`:
the box `[0, 5] × [−5, 0] × [0, 5]` turned a quarter about `x` and
cornered at the 80° cone's apex, its side holding the axis. The side
cuts the cone in two generators through the apex, which the section
value lists as the apex's node and four rays (`PlaneConePose`). Every
op, either member order, now refuses `NodeUnbuilt { GermOnNode }`: a
germ of the vertex pair at the apex is read at its site, the node,
through `join::germ_branch`, which names no arc there. Before plane ×
cone was on the value the germ took a line through the apex
(`apex_line`, by its heading) and every op went on to refuse
`GermSectionOpenConic` at the hyperbola the box's far faces cut. The
row is re-baselined to the node refusal.

The smaller box at the 10° and 30° cones' seam
(`a_small_box_whose_side_holds_the_wrap_seam_builds_every_op`) builds
every op on the same path, so it is not every vertex pair at the node.
Not read further: which reader mints the germ at the node (the vertex
pair's star walk, or `node.rs`'s claims trace), and why the 80° pose
reaches it.

## Done when

A vertex pair at a line pair's apex node reads its germs from the
node's own arcs (`node::apex_arc`, as the pierce at the apex does in
`vtxfac`), or refuses with a row that says why; the 80° row then
reaches the open conic again or builds.
