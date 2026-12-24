---
id: a-closed-spline-edge-of-both-solids-is-copied-by-no-joiner
kind: issue
title: A section loop along a closed spline edge of both solids refuses as a single-site loop: the joiner copies a closed circle or ellipse only
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Filed by the `sectarms/germs-order-along-a-spline-edge` lane.

## What

A germ along a spline edge of both solids is matched with the germ at the
edge's other end (`topo::boolean::join::ends_facing`). A closed edge has
one vertex, so both germs are on one record and the segment is the whole
edge. `join::site_cell` asks `chord_join::copies_closed_edge` whether the
joiner can copy it, which takes a circle or an ellipse, and the join
refuses `JoinError::SingleSiteSectionLoop`.

No operand reaches this yet: `sectors::one_segment` refuses a spline
edge of both solids first (`GermEdgeCarrierUnsupported`). It is pinned
on restated edges by
`join_ends_rows::a_closed_spline_edge_is_a_one_site_loop`.

## What it needs

`chord_join::closed_edge_spec` states the copy from the edge's own spec,
so what is missing is which way the chord runs
(`closed_chord_runs_forward`) read for a spline, and in the join the
turn of a one-site record's two germs, which `EdgeLoop` reads off a
conic's parameter, with a second point for the reach where a conic has
its antipode.
