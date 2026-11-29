---
id: main-red-the-cleave-nurbs-lanes-unminted-m7-8-cube-now-finishes
kind: issue
title: Main red: review_cleave_nurbs_lane's unminted M7-8 cube now finishes, so its two rows that expect the finish to refuse it fail
status: open
opened: 2026-11-29
priority: P2
cost: E
---


Found by the gather-carries lane's differential (PR 7723, 2026-11-29): red
on main at `4206b45f39` and on the branch alike, held by no open row.

`topo`'s `review_cleave_nurbs_lane::a_disjoint_union_with_the_m7_8_cube_grafts_its_carriers`
and `::subtracting_an_enclosed_m7_8_cube_refuses_before_the_void_door`
both build their cube through `finished_m7_8_cube`
(`crates/topo/tests/review_cleave_nurbs_lane.rs`), which asserts that the
cube with its NURBS wall's pcurves unminted is refused by the finish
(`expect_err("the unminted M7-8 cube is not a finished body")`). It now
finishes: the panic prints the `AtRestBody`. The likely cause, not
bisected: DESIGN `[one-way.places]`' at-rest row now has the finish
complete a body's pcurve rows before its verdict ("keeps every stored
row and derives each missing one"), so an unminted wall is no longer a
refusal. If so, the fixture's premise is the retired one, and the fix is
the fixture's (finish the cube directly, and keep whatever the rows
assert about the doors). (gather-carries lane)
