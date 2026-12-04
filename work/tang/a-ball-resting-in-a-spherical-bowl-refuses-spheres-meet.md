---
id: a-ball-resting-in-a-spherical-bowl-refuses-spheres-meet
kind: issue
title: A ball resting in a spherical bowl of a larger radius refuses SpheresMeet with a Zero verdict: the point-touch door reads convex spheres only
status: open
opened: 2026-11-30
priority: P3
cost: M
refs: [a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported]
---

Found by the lane closing `a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported` (branch `tang/ball-on-brick-pole`). Measured once at the default ε; not pinned.

## Measured

The bowl is the brick `[−3, 3] × [−2, 1] × [−3, 3]` less the ball of radius 2 about `(0, 1, 0)`; the unit ball about the origin rests in it, touching the bowl's sphere from inside at `(0, −1, 0)`. Both balls are poled along `(1, 2, 3)`. `bowl ∪ ball` refuses

```
SpheresMeet { operand: A, face: <the bowl's sphere face>,
  verdict: Zero(Classified { margin: 0.0, band: { zero: 1e-9, escalate: 1e-8 } }) }
```

## Why

`boolean::point_touch` reads two CONVEX spheres outside one another (`sphere_sphere` returns none unless both faces' senses are outward). Here one face is the bowl's, its material outside its sphere: the normals are opposed at the touch and `κ_rel = 1/r − 1/R > 0`, so it is C1's point touch, and the census's lane already confirms it (`census::point::sphere_sphere`, the inside arm).

## What a fix owes

The door's sphere × sphere reading taking a convex sphere inside a concave one of a larger radius: the gap `(R − r) − |c₂ − c₁|`, the point on the big sphere away from the small one's centre, `κ_rel = 1/r − 1/R` levered as the census levers it. A convex sphere inside a convex one (a ball inside a ball, touching) is aligned tangency, containment, and is not this row.
