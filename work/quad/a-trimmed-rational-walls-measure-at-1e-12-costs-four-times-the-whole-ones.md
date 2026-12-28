---
id: a-trimmed-rational-walls-measure-at-1e-12-costs-four-times-the-whole-ones
kind: issue
title: A trimmed rational wall's measure at eps 1e-12 costs four times the untrimmed one's
status: open
priority: P2
opened: 2026-12-24
---

## Measured (PR 10291's reviewer, 2026-12-24, at 703fd5c39; debug, one thread)

`mass_properties` at `pinned_resolution`, the lofted cylinder of radius 1
less a brick `[0.3, 1.5] × [0.3, 0.5]` over the `z` given:

| body | ε 1e-9 | ε 1e-12 |
|---|---|---|
| the cylinder alone | 1.3 s | 10.2 s |
| less the brick, z in [0.3, 0.6], one ring | 1.9 s | 45.9 s |
| less the brick, z in [0.3, 1.6], no ring | 1.9 s | 42.2 s |

The ring is not the cost: the notch without one takes as long. A run on
PR 10291's branch with a like body agrees at the uncut and ringed ends (18 s
and 51 s at 1e-12). The region proof takes 0.3 s of it. Not timed in
release.

## Owed

Where the rounds go, and whether a trimmed rational wall reaches the same
resolution in fewer.
