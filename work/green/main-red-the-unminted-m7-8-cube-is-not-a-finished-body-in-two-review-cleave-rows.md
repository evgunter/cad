---
id: main-red-the-unminted-m7-8-cube-is-not-a-finished-body-in-two-review-cleave-rows
kind: issue
title: topo's review_cleave_nurbs_lane rows red on main: the unminted M7-8 cube is not a finished body
status: open
opened: 2026-11-29
priority: P2
cost: E
---


Found by `boxfinish/wall-roots`'s fix-pass gates. Red on main at
`4b57f4dc01` and at that branch's merged head alike; the branch's diff
does not touch `topo` or `step-import`. Two rows of
`crates/topo/tests/review_cleave_nurbs_lane.rs`:

- `a_disjoint_union_with_the_m7_8_cube_grafts_its_carriers`
- `subtracting_an_enclosed_m7_8_cube_refuses_before_the_void_door`

The first panics at `review_cleave_nurbs_lane.rs:185`: "the unminted
M7-8 cube is not a finished body: AtRestBody { … }". The payload was
not read further and the cause is not traced. Both rows were green on
main at `f21ca495ca` (that branch's earlier full `topo` run), so a
merge between `f21ca495ca` and `4b57f4dc01` turned them red. The merge
was not bisected.

## Merged from `main-red-the-unminted-m7-8-cube-is-not-a-finished-body`

Found by `oneround/spline-control-rounding`'s slow-set pass (PR 7652),
red the same on that branch's head and on its merge base `812374b83a`
(default ε):

- `topo::all review_cleave_nurbs_lane::a_disjoint_union_with_the_m7_8_cube_grafts_its_carriers`
- `topo::all review_cleave_nurbs_lane::subtracting_an_enclosed_m7_8_cube_refuses_before_the_void_door`

Both panic at `crates/topo/tests/review_cleave_nurbs_lane.rs:185`: "the
unminted M7-8 cube is not a finished body", so the fixture the two rows
share no longer passes the finished-body gate, before either row reaches
what it tests.

## Past the fixture (2026-12-29)

With the fixture's check on the unminted cube taken out, on the branch of
PR 12107 at ε 1e-9: the disjoint union passes, and the subtraction of the
enclosed cube is red for its own reason, since it now builds, one solid of two
shells. An edge a gap off a wall is read clear of it there. So the row's
refusal comes out with the fixture's repair, and the body it builds wants its
volume held.
