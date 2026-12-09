---
id: a-nodes-edges-in-one-sector-refusal-has-no-row-that-reaches-it
kind: issue
title: a node's EdgesInOneSector refusal has no row that reaches it
status: open
opened: 2026-12-09
priority: P3
cost: E
---


Found by TANG U2d (branch `tang/pinch-u2d-star`), which reads a rim
through a node as its vertex's star (`boolean/vtxfac.rs`, `site_fan`).

`NodeWhy::EdgesInOneSector` refuses where two edges at a node lie in
one of its four sectors and no read orders them:

- two of one operand's edges in a row in one sector (`site_fan`, the
  `next == q` check, kept from U2c);
- an edge of one operand other than a half of its own rim, in a sector
  the partner's rim cuts, where the two halves of that sector class
  differently against the partner's material (`site_fan`'s
  `edge_class`): a seam beside the partner's rim line, whose side of
  the partner's cap no read gives;
- two rims tangent at the node, whose caps' line lies in the walls'
  tangent plane (`mint_node`, `bool_node_cap_line` Zero).

No row reaches any of the three. The class U2d builds puts every rim
half in a sector of its own (`rim_star_nodes`), and the tee with the
main's seams at the nodes, whose seam halves lie along the branch's rim
line, classes them without the cap's side (the walls' side decides
them). No pose for the second arm is known.

Done when a row reaches each arm, or each is shown unreachable and the
refusal retires.

