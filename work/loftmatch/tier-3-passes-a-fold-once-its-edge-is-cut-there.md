---
id: tier-3-passes-a-fold-once-its-edge-is-cut-there
kind: issue
title: Tier 3 passes a body whose faces fold through each other at a vertex, so a hand-cut or imported one stands
status: closed
opened: 2026-12-24
priority: P1
cost: H
closed: 2026-12-29
pr: 12133
branch: loftmatch/tier-3-fold
---

Two faces that fold back on each other along an edge pass through each
other past the fold. While the edge is whole, tier 3 refuses it
`MixedDihedral`. Cut at the fold, each piece is by itself a crease that
closes toward its end, and tier 3 passes the body.

**Measured** (2026-12-24, LOFTMATCH's turning-seam lane, default ε). The
40 × 30 rectangle and the radius 8 circle of four arcs, ten apart and
matched in order, the circle's first joint at 45 degrees
(`sweep::test_support::rectangle_to_split_circle(45.0)`), built with no
edge read for a turn (`test_support::loft_body_unparted`), and each strut
cut by `split_edge` at 0.681818 of its length, where its walls fold:

- `topo::validate_geometric`: `Ok`;
- the census (`topo::validate_pseudomanifold`): refused, `EdgeEdgeCross`
  between struts;
- the self-intersection certificate (`topo::clearance::embedded`):
  `Crosses`.

**Who can meet it.** Not the loft: its one operation reads flat, fold and
pinch before it cuts, and refuses the last two. A body cut by hand, or
imported from a file with a vertex there, passes tier 3, which is all that
a finished body is gated at
(`work/restfront/a-finished-body-is-gated-at-tier-3-alone-so-a-body-the-census-refuses-finishes.md`).

**What would tell it.** At a vertex of two edges between the same two
faces, one convex and one concave there, both faces close toward it. The
reading that `geom_brep::WedgeWalk::changes` takes at a change (both
normals clear of zero, and aligned) is the one to take at that vertex.
