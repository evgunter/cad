---
id: main-red-the-unminted-m7-8-cube-is-not-a-finished-body
kind: issue
title: Main red: topo's review_cleave_nurbs_lane rows find the unminted M7-8 cube not a finished body
status: open
opened: 2026-12-01
---

Found by `oneround/spline-control-rounding`'s slow-set pass (PR 7652),
red the same on that branch's head and on its merge base `812374b83a`
(default ε):

- `topo::all review_cleave_nurbs_lane::a_disjoint_union_with_the_m7_8_cube_grafts_its_carriers`
- `topo::all review_cleave_nurbs_lane::subtracting_an_enclosed_m7_8_cube_refuses_before_the_void_door`

Both panic at `crates/topo/tests/review_cleave_nurbs_lane.rs:185`: "the
unminted M7-8 cube is not a finished body", so the fixture the two rows
share no longer passes the finished-body gate, before either row reaches
what it tests.
