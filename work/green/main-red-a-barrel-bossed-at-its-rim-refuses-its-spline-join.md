---
id: main-red-a-barrel-bossed-at-its-rim-refuses-its-spline-join
kind: issue
title: Main red (slow set): a barrel bossed at its rim refuses to shave back, at the join of a spline edge
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11095
priority: P1
---


`sweep::all a_vertex_beside_a_lofted_wall_joins::a_barrel_bossed_at_its_rim_and_shaved_is_the_barrel_again`
(slow set, `crates/sweep/tests/a_vertex_beside_a_lofted_wall_joins.rs:68`)
panics at the default ε:

    the boss shaves off: JoinCarrierUnsupported { edge: EdgeKey(30v5), carrier: Nurbs, closed: false }

Red on PR 10970's old head and on a branch from main `9b3929cc23f` that
changes one refusal in `chart_region.rs`, which this body does not reach by
its message. It is red with the same message on main at `229dae4d8a`,
`d91aac83bb`, `232fb375b9`, `6eef550e4d` and `7bb6d206eb`, and in the nightly
of 2026-12-25 at the default and the least ε. The boss unites; it is the
subtraction that takes it off again that refuses. Not bisected.

`work/splice/joining-a-spline-carrier-is-unbuilt.md` holds the refusal; no
row holds this test. To find out: which merge made the join meet a spline
edge here, and whether the row should be pinned at the refusal.

## Closed (PR 11095, 2026-12-25)

PR 10717 made it. Since then a section's chord on a spline wall stores its
section's whole curve, so it no longer ends at the vertex, reads no crease
there, and was kept beside the cap's line, whose far end no spline read. The
join keeps the line now (`edge_join::kept_edge`). The row stays pinned at the
barrel coming back, and holds it to its volume.
