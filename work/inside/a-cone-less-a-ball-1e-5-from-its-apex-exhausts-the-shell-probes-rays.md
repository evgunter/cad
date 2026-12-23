---
id: a-cone-less-a-ball-1e-5-from-its-apex-exhausts-the-shell-probes-rays
kind: issue
title: A cone less a ball whose section passes 1e-5 from the apex refuses RayExhausted at the shell probe
status: open
opened: 2026-12-23
---


The full cone of base radius 1.2 and half angle 30° about `y`, less a ball
of radius 0.05 centred on its lateral face `0.05 + d` down a generator
turned 0.7 off the seam, so that the section passes the apex by about `d`.
At ε 10⁻⁹:

| `d` | `A ∖ B` | volume of `A ∖ B` plus `A ∩ B`, less the cone's |
|---|---|---|
| 10⁻², 3·10⁻³, 10⁻³, 10⁻⁴ | builds | under 10⁻¹⁵ |
| 10⁻⁵ | `Pieces(Probe { source: RayExhausted })` | not built |

`A ∩ B` builds at every one of them. Before the cone's region read a
spline edge, the difference refused `PartialConeFace` from `d = 3·10⁻³`
down (`point-in-solid-refuses-a-ruled-face-a-spline-bounds`), so this is
the next obstacle on the same pose, not a new refusal of a body that
built.

**Not traced:** which readings each ray ended on. The candidates are the
cone face's region, whose paths near the apex are as short as `d`, and
the ball's trimmed face, both bounded by the same section.

`sweep`'s `germ_sphere_no_crossings::a_ball_scraping_past_a_cones_apex_subtracts`
holds the pose at `d = 10⁻⁴`.

Found by EMBEDGATE, 2026-12-23.
