---
id: bodies-the-one-divisions-rows-do-not-build
kind: issue
title: Bodies the one division's rows do not build: raised and declining end to end, a floored short loop in a run, longer and closed runs, cone rims at two radii
status: open
opened: 2026-12-15
priority: P3
cost: M
---


The one division (PR 9351) is pinned one level down, or not at all, on these shapes. No body of the suites builds them:

- **A run both raised (the re-read) and declining, end to end.** `division::tests::a_raised_run_declines_a_point_only_within_one_chord_finer_than_the_bound` reads the bound on a laid division. No body was searched for. A search would sweep the folding cells at δ = ρ(1 − cos(π/N)), so that a rim ties the certificate.
- **A two-rim short loop held by a floor inside a run, unraised and raised.** The floor clause is pinned only by a constructed floor handed in (`a_rim_a_floor_holds_past_the_division_keeps_its_points_as_lines`).
- **Runs of three or more faces chained through rims, and closed runs beyond the torus's two-face cycle.**
- **Cone rims at two radii, with a notch on each.**
- **The lens fixpoint's bound** (`division::lay`, `MAX_LENS_ROUNDS`): no body reaches it.
