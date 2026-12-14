---
id: main-red-a-lofted-cylinder-less-a-ball-on-its-axis-refuses-the-cut-at-a-spline-crossing
kind: issue
title: main red: the lofted cylinder less a ball on its axis refuses its cut, SplineCrossingUnsettled (Reach)
status: open
opened: 2026-12-05
priority: P2
---


Filed by BOXFINISH's unit-vec2 lane on 2026-12-05.

`sweep::all a_lofted_cylinder_less_a_ball_holds_its_volume::a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form`
(`crates/sweep/tests/a_lofted_cylinder_less_a_ball_holds_its_volume.rs`,
a slow-set row) fails on `origin/main` `2247d94daf` (local, default ε,
CI's opt-level 1) in 0.2 s, where the slow-set note in
`.config/nextest.toml` records it at 98.4 s:

`the cut cylinder builds: Err(SplineCrossingUnsettled { operand: A, edge: EdgeKey(5v1), face: FaceKey(2v1), face_of: B, why: Reach })`

The same payload on `boxfinish/unit-vec2`. No open row names it
(`work/partframes/a-post-through-a-domed-cubes-spline-top-misses-its-section-image-by-2e-7.md`
cites the file as a ball cut that builds). Unmeasured: which merge
turned it red.
