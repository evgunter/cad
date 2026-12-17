---
id: main-red-the-rim-ball-r-0-1-pin-no-longer-matches-mains-stop
kind: issue
title: Main red: cylinder_sphere_frame's ball r 0.1 across the rim no longer matches its pinned stop
status: closed
opened: 2026-12-06
closed: 2026-12-14
pr: 8993
---


## Finding

Reported 2026-12-06 by review A of EMBEDCHART's PR 8558
(`embedchart/shallow-seam-vertex`), which ran the sphere, cone and shell
modules of `sweep::all` on that PR's merge base (`main` at `e0acee482`)
and its head. **Not re-run by the filer.**

`sweep::all cylinder_sphere_frame::a_ball_across_a_cylinder_wall_r_0_1_across_the_rim`
(`crates/sweep/tests/cylinder_sphere_frame.rs`) is red on base and head
alike: the run's stop no longer matches the pin
(`test_utils::pinned_red::row`, the whole `{off:#?}` list). The pin
holds main's one stop, B ∖ A refused at the slit, which SECTARMS' open
row `a-rim-ball-refuses-b-minus-a-at-the-slits-unread-carrier-since-the-periodic-loop`
names. GREEN's `main-red-a-ball-r-0-1-across-the-cylinder-rim-refuses-b-minus-a-at-edge-in-face`
is closed. So the stop has moved under its pin, and no open row holds
the red. What it says now is to be read off a run (it is in the slow
set): re-pin it to the new stop if that stop is the truth, or file the
regression on its owner if not.

Its neighbour in the same run,
`a_lofted_cylinder_less_a_ball_holds_its_volume::a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form`
(`SplineCrossingUnsettled`, Reach), is held by GREEN's two open rows
`main-red-a-lofted-cylinder-less-a-ball-on-its-axis-refuses-the-cut-at-a-spline-crossing`
and `main-red-a-lofted-cylinder-less-a-ball-refuses-its-spline-crossing-on-reach`
(one of them is a duplicate of the other).

## Closed 2026-12-14 (SECTARMS' PR 8993)

The moved stop was the pad guard: at ε 1e-9, A ∪ B, B ∪ A and A ∖ B
read pad 8.79e-7 against `guard=Some(4.8e-7)` beside B ∖ A's refusal
(`work/spiricarm/the-cylinder-sphere-frame-pad-table-drifted-past-its-guard-on-main.md`,
its 2026-12-01 entry). PR 8993 builds B ∖ A and closes SECTARMS' row,
and re-pins the r 0.1 row at ε 1e-9 to that pad-guard stop alone, under
spiricarm's row.
