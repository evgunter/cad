---
id: main-red-the-rim-arc-row-pins-a-margin-main-no-longer-reads
kind: issue
title: main red at 1e-6: a_rim_arc_beside_a_bent_spline_wall_is_taken_on_the_cylinder pins a margin that main no longer reads
status: open
opened: 2026-12-26
---

At ε 1e-6, `crates/sweep/tests/a_rim_arc_on_a_cylinder_beside_a_spline_wall.rs`
pins the refusal by its margin, `1.397e-6`, and the union now reads
`1.4707122796846742e-6` in the same typed refusal (`PierceCurvature`, in band).
Red on main alone at `ed3a3f3607` and at `9039b19821` with PR 10955's branch,
by the same margin. Which change moved the margin was not looked for.

At 1e-9 and 1.37e-12 the row passes.

The closed row
`work/green/main-red-a-rim-arc-beside-a-bent-spline-wall-escalates-pierce-curvature.md`
says why the refusal is right there.

**Done when** the change that moved the margin is named and is right, and the
row pins what main reads.
