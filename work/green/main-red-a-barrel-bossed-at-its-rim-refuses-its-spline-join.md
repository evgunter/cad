---
id: main-red-a-barrel-bossed-at-its-rim-refuses-its-spline-join
kind: issue
title: Main red (slow set): a barrel bossed at its rim refuses to shave back, at the join of a spline edge
status: open
opened: 2026-12-25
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

**Bracket.** It passes on main at `5240462bdac`, `f78e733a564` and
`3335d8fe489` (PR 10779's merge, 2026-12-24 21:41Z), and the
nightly's commit `977a256b551` is red. What moved it merged between those two.
(REACHHOLD, 2026-12-25; run locally at the default ε, `opt-level` 1.)

The two edges are a spline, stated by the marched section of the loft's wall, and
a straight line that the merge drew (measured on PR 11065's head). They are two
curves, so that PR, which joins two pieces of one stated curve, leaves the row
red.
