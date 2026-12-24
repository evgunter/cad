---
id: ball-poled-rounds-a-small-tilt-away
kind: issue
title: sweep's test helper ball_poled takes its turn as an acos, so a pole tilted by under about 1.5e-8 is not tilted
status: open
opened: 2026-12-24
priority: P2
cost: E
---

`sweep::test_support::ball_poled` (`crates/sweep/src/test_support.rs`) turns
its ball by `acos(y · pole)`. A tilt `t` under about `1.5e-8` has a cosine
that rounds to 1, so the ball is not turned at all, and one a little over is
turned by the wrong angle (`2e-8` comes out `2.107e-8`). It also leaves the
ball as it is where `|y × pole|` is under `1e-12`.

A row that tilts a ball by a few ε through it therefore reads the ball
upright at 1e-9 and finer and passes on a pose that it does not have. That
happened in `a_rod_through_a_lofted_wall`'s first tilted rows, which now turn
the ball by the angle itself (`ball_turned_off_y`).

## Done when

The helper turns by `atan2(|y × pole|, y · pole)`, with no floor on the axis
but zero, and the suites that call it are run: every pose it turns moves by
rounding. The callers that tilt by less than `1.5e-8` are listed, and what
their rows then say is read again. None is searched for yet.
