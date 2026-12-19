---
id: a-turned-flat-cone-on-its-base-is-refused-by-budget-where-as-built-it-holds
kind: issue
title: a valid flat cone on its base disc holds as built and is refused Budget { Pairs 65536 } turned, at both scalars: its verdict depends on its pose
status: open
opened: 2026-12-06
priority: P1
cost: H
---


## Finding (embed/wedge-clears, 2026-12-06)

The body: the triangle `(0,0) (1,0) (0,h)` revolved a full turn
(`sweep::revolve`, about the sketch `y` axis), ε 1e-9. Tier 3 passes it.

Read (sweep's `injective` helper, budget 65 536), at f64 and Interval,
on main `2c29c86cc` and on `embed/wedge-clears` alike:
- as built: `Holds` at its root (0 splits), at `h = 25ε` and `500ε`;
- the sketch plane turned about `(0,0,1)` by 0.3, `(1,0,0)` by 0.7,
  `(1,2,3)` by 0.9 and `(3,−1,2)` by −1.3: `Refused(Budget { Pairs
  65 536 })` on cone × disc, at `h = 500ε` in all four turns, and at
  `h = 25ε` in all four on `embed/wedge-clears` (main convicts two of
  them instead: `main-convicts-a-flat-cone-on-its-base-of-crossing-where-its-faces-part-within-the-band`).

So the verdict of a valid body depends on its pose. Not traced: which
pairs the turned walk spends its budget on, or why the root certifies
as built and not turned.
