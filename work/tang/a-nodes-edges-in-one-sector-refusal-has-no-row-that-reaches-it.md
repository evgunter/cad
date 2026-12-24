---
id: a-nodes-edges-in-one-sector-refusal-has-no-row-that-reaches-it
kind: issue
title: a node's EdgesInOneSector refusal blocks the rim class as extruded, a seam at the node beside a rim
status: closed
opened: 2026-12-09
priority: P1
cost: M
closed: 2026-12-10
---


Found by TANG U2d (branch `tang/pinch-u2d-star`), which reads a rim
through a node as its vertex's star (`boolean/vtxfac.rs`, `site_fan`),
and reached by review 1 of its PR 8825 (m1). The id predates the reach;
it is kept.

## What

U2d's rows (`crates/sweep/tests/rim_star_nodes.rs`) turn every seam off
the nodes. With the seams where the extrusion puts them, at the nodes,
none of the class builds: `NodeWhy::EdgesInOneSector` refuses, in every
op and both orders. U2 says a seam's place must not decide whether an op
builds, so this blocks the class's as-extruded case. Pinned as refusing
in `rim_star_nodes::edges_in_one_sector_and_tangent_rims_refuse_by_name`:

- **Arm 1: two of one star's edges in a row in one sector**
  (`site_fan`, the `next == q` check). The end cut at `z = 2y` with its
  seam at the node, against a rod through: the seam and the rim's half
  both leave into one sector. Names the end.
- **Arm 2: a seam in a sector the partner's rim cuts**, where the
  sector's halves class differently (`site_fan`, `edge_class`). A mouth
  or a foot at `z = y/2` against a rod about `y` as extruded: the rod's
  seam lies beside the mouth's rim line in one sector, and its side of
  the mouth's cap is not read. Names the rod. This is the as-extruded
  mouth and foot, the case that matters most.

## Routes (TANG orchestrator's ruling, review 1 of PR 8825)

- **Arm 1: no new read** (likely). The orbit order is the star walk's.
  A wall corner from sector `q` back to `q` crosses no ray or all four,
  and the other corners' crossings are fixed by their edges' sectors (in
  the steep end the cap crosses two, the other wall corner two): the
  four make one turn, so this corner crosses none. Both edges lie in one
  sector of one wall, so no class changes between them unless the
  partner's rim cuts that sector (arm 2). The fan walk changes; nothing
  is read.
- **Arm 2: plumb the sweep's decision.** The order is the sign of the
  seam's direction against the partner's cap normal, `n_c·â`: the seam
  half's side of the cap plane. The sweep decides exactly that where it
  splits the seam at the node, a line × plane crossing read from the
  seam's endpoints' signed distances. Hand it to the node pass: one
  owner per fact, plumbing, not a new read.

## Out of scope: two rims tangent at the node

Two rims whose caps' line lies in the walls' tangent plane leave the
node tangent to each other, and their order is second order: no read
decides it. That arm refuses its own reason, `NodeWhy::TangentRims`,
naming the operand whose rim is a straight ruling where one is (both
otherwise), pinned in the same row: the square mouth, a rod's square
end and the foot against a rod about `y` cut lengthwise by `x − z = 1`.
It stays refused; this row does not build it.

Done when arms 1 and 2 build: the class's poses as extruded answer as
U2d's rows do with the seams turned off.

## Closed (2026-12-10, branch `tang/pinch-u2e-seam`)

Arms 1 and 2 are built (`boolean/vtxfac.rs`, `site_fan`; the sweep's
`reduce::LineSides`), and with every seam at the nodes the steep end,
the steep foot, the steep mouth's two rims, and the mouth and the foot
at `z = y/2` answer every op as with the seams off, both orders, as
built and re-posed (`crates/sweep/tests/rim_star_nodes.rs`). They
answer alike off the seams' own edges: a rim's vertex where a seam
meets it stands where the seams-off result joins it away, and a touch
two vertices then make carries their vertex–vertex record. Measured on
main first: all 180 cells of U2d's rows with the seams at the nodes
refused `EdgesInOneSector`.

- **Arm 1** needed no read: the orbit's corners cross the four rays
  once between them, so a corner between two edges in one sector
  crosses none (`site_fan`).
- **Arm 2** is plumbing: the planar lane records, for the line edge it
  read, its side of a plane face beyond a vertex it splits or ends at
  on the plane, or that it lies in the plane (`LineSides`), and the
  node pass reads the seam's own edge there, through the edges it was
  split from.

Residue, each its own file:

- the square mouth and the foot as extruded, where the seam lies along
  the trace and has no side:
  `a-seam-along-the-partners-trace-at-a-node-is-unbuilt` (P1);
- a seam in band of the node beside a rim escalates by sweep order: on
  `a-seam-near-a-node-on-a-rim-refuses-by-sweep-order`;
- the steep foot `∖` rod's self-touch with the seams at the nodes, unread at
  tier 3′: on `censusread/a-pair-with-a-mouth-on-each-sheet-is-unread`. The
  mouth `∪` rod's is read since 2026-12-23.
