---
id: ball-poled-rounds-a-small-tilt-away
kind: issue
title: sweep's test helper ball_poled takes its turn as an acos, so a pole tilted by under about 1.5e-8 is not tilted
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P2
cost: E
---

`sweep::test_support::ball_poled` (`crates/sweep/src/test_support.rs`) turned
its ball by `acos(y · pole)`. A tilt under about `1.5e-8` has a cosine that
rounds to 1, so the ball was not turned at all, and one a little over was
turned by the wrong angle (`2e-8` came out `2.107e-8`). It also left the ball
as it was where `|y × pole|` was under `1e-12`, and took a pole that is not of
unit length to be one: `(0.3, 1, 0.2)` turned nothing.

A row that tilted a ball by a few ε through it therefore passed on a pose that
it did not have. That happened in `a_rod_through_a_lofted_wall`'s first tilted
rows.

## What closed it

The helper turns by `atan2(|y × pole|, y · pole)` and leaves the ball alone
only where the cross product is zero. The row is
`a_poled_ball_is_turned_by_the_tilt_it_is_given`.

## The other callers

Every other row in a file that calls `ball_poled` was run at 1e-9 (the 19
files of `sweep`, and `mesh`'s `reach_probes`) with the old turn recorded
beside the new one wherever the two differed by more than `1e-15`. They
differed in `a_rod_through_a_lofted_wall`'s tilted rows only, so no other row
had been testing an untilted ball. `ball_poled_y` turns nothing.
