---
id: a-post-up-the-axis-of-a-spline-egg-takes-a-minute
kind: issue
title: A square post up the axis of a spline egg takes a minute to unite, subtract or intersect
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Measured on `splinewall/ovoid-probe` (`8ad512f803`, not for merge), release, ε 1e-9, bodies about 1 m tall: a square post up the axis of an egg, through both its poles, builds
right in every operation, in 58 to 78 s on the four-wall egg and 14 to 19 s
on a quarter turn, two or three cells at a time on four cores. The time is the
build's, before the result is measured. A slab across the egg's top takes 7
to 11 s, and the post through a wall of the same kind with no pole under a
second. Not traced.

Filed by SPLINEWALL.
