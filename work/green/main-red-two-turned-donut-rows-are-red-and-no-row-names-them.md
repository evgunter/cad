---
id: main-red-two-turned-donut-rows-are-red-and-no-row-names-them
kind: issue
title: main red: the cut and the drilled donut with turned torus faces also refuse at pinch corners, and no row names them
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Two rows of `sweep`'s `all` binary fail on main at `77675aecf5`, run at the
default ε (1e-9). They are red at `a48dcc6dbf` too, with the same messages. No
file under `work/` names either. No cause or merge was looked for.

- `a_torus_is_claimed_once::a_cut_donut_whose_torus_faces_are_turned_is_refused`
  (`crates/sweep/tests/a_torus_is_claimed_once.rs:136`): "the donut less
  x > 1.2, its torus faces turned". It finds `SeamRegionOvercovered`, and two
  `PinchCornerCrossed` that the row does not expect.
- `a_torus_is_claimed_once::a_drilled_donut_whose_torus_faces_are_turned_is_refused`
  (the same line): "a round (true) rod tilted 0, its torus faces turned". It
  finds `SeamRegionOvercovered`, and four `PinchCornerCrossed` that the row does
  not expect.
