---
id: main-red-a-spline-capped-boxs-shell-door-rows-red-again-on-e9e7d098f
kind: issue
title: main red: sweep shell_general_door's two spline-capped-box rows fail again on e9e7d098f
status: open
opened: 2026-12-14
priority: P1
cost: M
---


Filed by the SCALAR orchestrator from PR 9170's fix-pass report (lane run, 2026-12-14).

## Measured

Two slow rows in `crates/sweep/tests/shell_general_door.rs` fail on `origin/main` `e9e7d098f` in a debug run at the default ε:

- `shell_general_door::a_spline_capped_box_moves_every_chart_onto_its_closed_form` fails its assertion "each cap edge is a moved side's section of the fit".
- `shell_general_door::shelling_a_spline_capped_box_refuses_past_the_door` builds where it expects a refusal.

Both rows had rows of their own before, all closed: `main-red-a-spline-capped-boxs-chart-move-refuses-pcurve-unminted` (GREEN, PR 8085) and `work/walks/a-spline-capped-boxs-chart-move-leaves-its-caps-pcurve-unminted` (PR 9052). The failure messages differ from those rows': the first now fails on the cap edges' sections rather than on `Pcurve Unminted`. No open row covered them as of `e9e7d098f`.

## Not known

Which merge turned them red again. Bisect over `main` from PR 9052's merge to `e9e7d098f` with `cargo nextest run -p sweep --test shell_general_door -E 'test(spline_capped_box)'`. The program whose merge moved them is told on its log once found.
