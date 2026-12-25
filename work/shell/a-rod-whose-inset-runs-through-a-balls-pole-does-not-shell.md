---
id: a-rod-whose-inset-runs-through-a-balls-pole-does-not-shell
kind: issue
title: a rod on a ball does not shell where the inset rod's wall runs through the ball's pole
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `shell/marched-moved-edge`.

A rod of radius 4 mm whose axis passes 3 mm off a ball's polar axis, united with
the ball and shelled by 1 mm. The inset rod has radius 3, so its wall runs through
the inset ball's pole, where the ball's chart is singular, and the shell escalates
at `pcurve_projected_sector`. The rod itself is ordinary, and the pole is where the
ball's chart was put. Beside that one pose, balls and rods shell
(`shell_pipe_tee::a_rod_on_a_ball_shells`).

A fix gives the edge an image on the ball's chart in two pieces that end at the
pole, or turns the inset ball's chart off the edge.
