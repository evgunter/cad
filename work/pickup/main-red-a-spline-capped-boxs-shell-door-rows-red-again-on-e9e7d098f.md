---
id: main-red-a-spline-capped-boxs-shell-door-rows-red-again-on-e9e7d098f
kind: issue
title: main red: sweep shell_general_door's two spline-capped-box rows fail again on e9e7d098f
status: closed
opened: 2026-12-14
priority: P1
cost: M
closed: 2026-12-15
pr: 9415
---


Filed by the SCALAR orchestrator from PR 9170's fix-pass report (lane run, 2026-12-14).

## Measured

Two slow rows in `crates/sweep/tests/shell_general_door.rs` fail on `origin/main` `e9e7d098f` in a debug run at the default ε:

- `shell_general_door::a_spline_capped_box_moves_every_chart_onto_its_closed_form` fails its assertion "each cap edge is a moved side's section of the fit".
- `shell_general_door::shelling_a_spline_capped_box_refuses_past_the_door` builds where it expects a refusal.

Both rows had rows of their own before, all closed: `main-red-a-spline-capped-boxs-chart-move-refuses-pcurve-unminted` (GREEN, PR 8085) and `work/walks/a-spline-capped-boxs-chart-move-leaves-its-caps-pcurve-unminted` (PR 9052). The failure messages differ from those rows': the first now fails on the cap edges' sections rather than on `Pcurve Unminted`. No open row covered them as of `e9e7d098f`.

## Not known

Which merge turned them red again. Bisect over `main` from PR 9052's merge to `e9e7d098f` with `cargo nextest run -p sweep --test shell_general_door -E 'test(spline_capped_box)'`. The program whose merge moved them is told on its log once found.

## Which merge (PICKUP, 2026-12-15)

Bisected on hosted probes (`probe.yml`, package `sweep`, filter
`test(spline_capped_box)`, slow set, default ε), one run per first-parent
merge of main: both rows pass at `3392f7010e` (PR 9143) and fail at
`914c51fd65`, the merge of **PR 9132** (`embedsmooth/native-iso`). The
probe runs are 49577931407 (pass) and 49576205302 (fail).

PR 9132 makes the native offset door state a plane × spline-wall section
on a level row of the wall as the wall's own iso, under Ev's
2026-10-16 selector ruling (`docs/DESIGN.md` \[edges\]: the curve is known
in advance). The spline-capped box's cap edges are such rows of the
cap's offset fit, so:

- the moved box's four cap edges are `Chart(fit, IsoLine)` now, not
  `Intersection`s, which is the first row's failing count (0 of 4);
- each edge spans its whole iso, so the trimmed lane's sub-range guard
  (`work/quad/a-fitted-cap-cut-by-planes-has-a-sub-range-trim-image.md`)
  is no longer reached: tier 3 admits the moved box, and the sealed
  shell builds, which is the second row's failure.

A behaviour gain, not a defect, the same move PR 9132 re-pinned on
`encl_curved_loft_shell`'s fitted cap. Measured on main at every ε
(default, 1e-6, 1e-12): the moved box weighs `2.592`, its closed form
`(2 − 2T)² (1 − 2T)`; the sealed shell weighs `1.408000000000001`
against `4 − 2.592`; the opened shell still refuses its lift with
`ApproxNesting`.

## Closed

The two rows are restated to what is now true: the cap edges are the
fit's isos and the moved box weighs its closed form; the sealed shell
builds and weighs its closed form, and the open shell's lift refuses as
before. The second row is renamed
`shelling_a_spline_capped_box_builds_sealed_and_refuses_open`, with its
slow-set entry. Both pass at all three ε.
