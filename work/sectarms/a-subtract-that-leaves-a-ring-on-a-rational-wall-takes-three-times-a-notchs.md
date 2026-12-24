---
id: a-subtract-that-leaves-a-ring-on-a-rational-wall-takes-three-times-a-notchs
kind: issue
title: A subtract that leaves a ring on a rational wall takes three times as long as one that notches it
status: open
priority: P2
opened: 2026-12-24
---

## Measured (2026-12-24, PR 10291's branch; debug, three runs at once)

`topo::subtract` of a brick `[0.3, 1.5] × [0.5, 0.7]` from
`lofted_cylinder(1.0)`:

| brick's z | wall | ε 1e-6 | ε 1e-9 |
|---|---|---|---|
| [0.3, 0.7] | a ring | 10.8 s | 17.5 s |
| [0.3, 1.7] | a notch | 5.7 s | 5.9 s |

Measuring the two results takes 2.7 s and 2.4 s at 1e-9, and tier 3 1.4 s
and 1.1 s, so the difference is inside the boolean. Where is not located.

## Owed

The time located.
