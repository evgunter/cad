---
id: main-red-the-unminted-m7-8-cube-is-not-a-finished-body-in-two-review-cleave-rows
kind: issue
title: topo's review_cleave_nurbs_lane rows red on main: the unminted M7-8 cube is not a finished body
status: open
opened: 2026-11-29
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
