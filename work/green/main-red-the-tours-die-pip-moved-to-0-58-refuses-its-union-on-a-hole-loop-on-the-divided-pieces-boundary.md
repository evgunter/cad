---
id: main-red-the-tours-die-pip-moved-to-0-58-refuses-its-union-on-a-hole-loop-on-the-divided-pieces-boundary
kind: issue
title: editor-core's each_pip_moved_into_its_neighbour row red on main: at 0.58 the pips' union refuses, every vertex of a hole loop on the divided piece's boundary
status: open
opened: 2026-11-29
---


Found by `boxfinish/wall-roots`'s fix-pass gates. Red on main at
`4b57f4dc01` and at that branch's merged head alike; it was green on
main at `f21ca495ca`. The branch's diff (`geom-brep`'s `quartic.rs`,
`curve_face/line_quadric.rs` and `pose.rs`) was the same in the green
and the red run.

`editor-core::all
the_tours_die_with_two_pips_run_together_builds::each_pip_moved_into_its_neighbour_builds_its_union_and_meets_a_fillets_door`
(`the_tours_die_with_two_pips_run_together_builds.rs:109`):

> #129:767741f704e8ebe6 = 0.5800000000000001: the pips' union builds and
> names: the fold refused at the step that folds in member 5 (read
> 12cdcd2e6d62): the Boolean op refused: the operands' sections could
> not be joined: every vertex of a hole loop lies on the boundary of the
> piece being divided off, so which piece holds it cannot be decided.

A merge between `f21ca495ca` and `4b57f4dc01` turned it red. The merge
was not bisected.
