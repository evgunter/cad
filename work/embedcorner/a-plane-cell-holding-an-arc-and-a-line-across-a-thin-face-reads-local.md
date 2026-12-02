---
id: a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local
kind: issue
title: A plane tangent to a hole at a vertex it shares alone with the hole's wall: both faces presented as points and no separator parts them (once: a thin face between an arc and a line read Local)
status: open
opened: 2026-11-22
priority: P0
cost: M
rides_with: a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving
---


## Finding

`topo::injective`'s `present_plane` (`crates/topo/src/injective.rs`)
hands a cell holding any curved edge to `curved_walls`, before its
line arms. `curved_walls` presents one curved edge alone
(`present_curved`, `present_wall`), or a corner of it with one other
edge (`corner_of`, `present_corner`, `vertex_corner`). A cell that
reaches across a thin plane face holds both sides of it. Between an
arc and a line, or at a curved short side with both its neighbours,
the cell holds no single corner, and the read is `Local` until a split
narrows the cell below the face's width. This is the curved form of
`a-plane-cell-holding-both-sides-of-a-thin-face-is-read-only-below-its-width`,
whose strip reading covers only line edges.

## Evidence (unmeasured beyond the census)

The planar trace of the per-solid census (that row, "Count") found
ten tests that refuse with the same three-edge exit beside a thin
curved shoulder or strut, 1e-5 to 2e-6 wide:

- `wedge_end_doors` (5), and its
  `a_cut_across_a_tangent_seam_describes_each_piece_by_the_rule`;
- `review_must_carry_rule_r*_probes` (2);
- `a_short_shallow_strut_between_wide_walls_is_a_corner` (2).

Their other face exits elsewhere (`leaves_line`'s corner departure,
`decide`d negative at the vertex), so a second cause may stand behind
this one. The strip lane did not run these tests. Measure them first,
with `STRIP_TRACE` on `embed/strip-measure` or `CV_TRACE` on
`embed/gate-measure`, before reading them as this cause.

## Re-measured (2026-12-02): ten of eleven hold; a plane tangent to a hole remains

Through the census door on main `cff2be1fe6` and on stuck-typing's head
`e8d3e2cd5f` (`embedcorner/remeasure-main`, `embedcorner/remeasure-stuck`):
the census's plane/plane exits are all gone (11 tests measured, the row's
10 plus a seventh `wedge_end_doors` test). Nothing of the row's cause
(`curved_walls` reading a thin face only below its width) remains on
its witnesses. The one test left,
`wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op`, refuses
on both trees at a plane × cylinder pair sharing vertex `5v1` alone, both
presented `Zero::Point`, unparted at depth 40: the plane is tangent to
the hole (by the fixture's name), so the two faces meet at zero angle at
the vertex. Banded P0 (a valid body refused at the door) and priced M on
that witness; the row is re-titled to it.
