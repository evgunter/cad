---
id: an-ellipse-edge-is-chorded-finer-than-its-worst-chord-asks
kind: issue
title: An ellipse edge is chorded finer than its worst chord asks, by its axes' ratio
status: open
opened: 2026-12-26
---

`sizing::ellipse_step` (`crates/mesh/src/sizing.rs`) sizes an ellipse
edge's chords from `major·(major/minor)²`, the arc length's bound times
the greatest curvature. No chord attains it: the two are taken at
different places. `[mesh.sizing]` (`crates/mesh/README.md`) asks for the
coarsest step whose worst chord lands at δ.

**The exact bound is the circle's on the major semi-axis.** The ellipse
is the unit circle stretched by its semi-axes. A chord across `h` about
the parameter `t` lies inside the ellipse and so is no further from it
than from the tangent at `t`, which is `s(t)·(1 − cos(h/2))`, with `s(t)`
the distance from the centre to that tangent, between the semi-axes. So
the worst chord sags `major·(1 − cos(h/2))`, attained about a major
vertex, and the step is `sagitta_step(target, major)`. The step taken now
is less by `major/minor`. This is one plane's case of the argument at
`sizing::spheroid_grid_steps`.

**What it costs**, on spheroids of radii 1, 1 and the ratio, at δ = 0.03
of the lesser radius, with each step (every triangle within δ on both):

| Body | Triangles now | With the exact step |
|---|---|---|
| ball, 10:1 | 924 | 560 |
| wedge of 1 rad, 10:1 | 484 | 120 |
| wedge of 4 rad, 10:1 | 724 | 360 |
| ball, 1:10 | 3596 | 3248 |
| wedge of 1 rad, 1:10 | 908 | 560 |
| ball, 2:1 | 360 | 342 |

**What it moves**: the mesh of every body with an ellipse edge, such as
an oblique cut through a cylinder or a cone, and with it their goldens.
