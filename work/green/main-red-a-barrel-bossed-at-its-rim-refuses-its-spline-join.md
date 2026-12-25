---
id: main-red-a-barrel-bossed-at-its-rim-refuses-its-spline-join
kind: issue
title: Main red (slow set): a barrel bossed at its rim refuses to shave back, at the join of a spline edge
status: open
opened: 2026-12-25
---


`sweep::all a_vertex_beside_a_lofted_wall_joins::a_barrel_bossed_at_its_rim_and_shaved_is_the_barrel_again`
(slow set, `crates/sweep/tests/a_vertex_beside_a_lofted_wall_joins.rs:68`)
panics at the default ε:

    the boss shaves off: JoinCarrierUnsupported { edge: EdgeKey(30v5), carrier: Nurbs, closed: false }

Red on PR 10970's old head and on a branch from main `9b3929cc23f` that
changes one refusal in `chart_region.rs`, which this body does not reach by
its message. It was not run on main itself, and not bisected.

`work/splice/joining-a-spline-carrier-is-unbuilt.md` holds the refusal; no
row holds this test. To find out: which merge made the join meet a spline
edge here, and whether the row should be pinned at the refusal.
