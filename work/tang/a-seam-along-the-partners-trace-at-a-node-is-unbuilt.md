---
id: a-seam-along-the-partners-trace-at-a-node-is-unbuilt
kind: issue
title: a seam at a node along the partner's trace (the square mouth and the foot as extruded) refuses SeamAlongTrace
status: closed
opened: 2026-12-10
priority: P1
cost: M
closed: 2026-12-10
---



Found by TANG U2e (branch `tang/pinch-u2e-seam`), which builds arms 1
and 2 of the closed row
`a-nodes-edges-in-one-sector-refusal-has-no-row-that-reaches-it`.

## What

The square mouth (a brick `[−3,3]² × [0,3]` less a unit rod about `z`)
and the foot (a plate under `z = 0` joined to a unit rod about `z`),
against a unit rod about `y` through, every rod as extruded, so every
seam passes through the nodes `±x̂`. The rod about `y`'s seam there is
the line `x = 1, z = 0`: it lies in the brick's (the plate's) face
`z = 0`, the cap, and on the rod's wall, so it is the trace of the rod's
wall in the cap, the germ the node mints beside the rim's half. The
sweep reads it lying in the plane (`reduce.rs`, the planar lane's line
arm, `(Zero, Zero)`) and records it lying there
(`reduce::LineSides`), so `site_fan` has no class for it in the sector
the rim cuts and refuses `NodeUnbuilt(SeamAlongTrace)`, naming the rod,
every op, both orders, as built and re-posed. The same holds for the
square mouth against the rod capped obliquely at `z = y/2`, naming the
rod, and against a foot about `y`, every seam at the nodes, where both
operands' seams lie in the other's cap and the refusal names A in both
orders (both measured, not pinned). With the seams off the nodes all of
these build (`rim_star_nodes`).

Pinned in
`rim_star_nodes::tangent_rims_and_a_seam_along_a_trace_refuse_by_name`
until built (now `tangent_rims_at_a_node_refuse_by_name`, the tangent
rims alone).

## Why it is not arm 2

Arm 2 hands the node pass the seam's side of the cap plane, which the
sweep decided. Here the seam has no side: it lies on the germ itself.
Building it means a germ that is an edge the operand already has, not a
null edge the node mints beside it: the trace's run would end on the
seam, whose pieces lie in the partner's face and are classed by the
in-plane settle (`reduce::settle_in_plane`), not by the fan. That is
the trace's case of `NodeWhy::EdgeAlongBranch`, which the node pass
refuses for the rays. Ev decided how on [ev] PR 8848 (merged), recorded
in `a-rim-through-a-node-whose-cap-the-partner-wall-crosses-is-unbuilt`.

Until it is built, `NodeWhy::SeamAlongTrace` is the interim refusal
that names the case.

Done when it is built per PR 8848's design: the seam lying in the cap is
on, folds, and names its germ by the edge; and the square mouth and the
foot as extruded answer every op as `rim_star_nodes` does with the seams
off the nodes.

## Closed (2026-12-10, branch `tang/pinch-u2f-trace`)

Built per PR 8848's paragraph (`boolean/vtxfac.rs`, `site_fan`,
`Fan::hang`, `mint_node`). A line the sweep read lying in the
partner's cap, where the cap's side decides its class, is on: it folds
by `sectors::fold_on_bound` and the germ beside it is named by its edge
(`Locus::OnEdge`); `node.rs`'s trace read takes that locus through to
`join::germ_branch`, reading the piece back to the operand edge it was
split from. Designer A's six cells (the foot against the rod through,
rod first) hung two bare struts in one wall corner; they now hang in
their arcs' order, each before the strut after it, as a ring's root
struts do. `NodeWhy::SeamAlongTrace` is retired: no pose it covered
still refuses.

The square mouth and the foot as extruded answer every op as with the
seams off (`rim_star_nodes`: both rows now run seams off and at the
nodes; the mouth and the foot against a foot about `y` and the
obliquely capped rod), with the vertex–vertex records where both
operands have a vertex at the node and the mouth `∪` rod through's
self-touch unread at tier 3′, as U2e's half-slope mouth. The near-node
seam row gained both poses; four cells at three zeros answer by order
on main too, added to `a-seam-near-a-node-on-a-rim-refuses-by-sweep-order`.
