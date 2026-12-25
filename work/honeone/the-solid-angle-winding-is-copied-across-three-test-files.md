---
id: the-solid-angle-winding-is-copied-across-three-test-files
kind: issue
title: the solid-angle winding of a planar body is copied in three test files (topo's fin crown, sweep's m5_pr12_fix_pass and tangent_cover_on_cylinder_pairs) with no shared home
status: closed
opened: 2026-11-17
closed: 2026-12-24
priority: P4
cost: E
---



## Finding

Found by the review of EMBED's winding-rule unit (`embed/winding-rule`,
PR 7071), 2026-11-17, while sweeping `crates/topo/tests` for hand folds of
the sense bit.

`crates/topo/tests/the_fin_crown_winds_as_a_solid.rs` computes a planar body's
winding number about a point as a sum of signed solid angles
(Van Oosterom–Strackee: `solid_angle`, `faces`, `winding`). Its own doc on
`faces` says the winding "has two more copies (`m5_pr12_fix_pass.rs`,
`tangent_cover_on_cylinder_pairs.rs`) and no shared home yet". Both of those are
in `crates/sweep/tests/`. No row covered it. ONEREAD's
`test-files-copy-small-vector-helpers` cites the fin crown only for its small
vector helpers.

## What closing it takes

One home in `test-utils`, read by the three files, or a statement in each of
why its copy differs.

Moved from ONEREAD to HONEONE on 2026-11-20, by `git mv`, when ONEREAD merged into HONEONE: ONEREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEONE carries.

## Closed (2026-12-24, tracker clean-up): merged into `test-files-copy-small-vector-helpers`

Both rows ask for one shared home for small geometry helpers that test files copy, and one of the three files is on both lists.
