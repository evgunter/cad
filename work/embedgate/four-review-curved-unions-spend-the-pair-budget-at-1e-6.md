---
id: four-review-curved-unions-spend-the-pair-budget-at-1e-6
kind: issue
title: Four of review_curved's unions spend the pair budget at ε 1e-6, on the disc's wall against the boss
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## Finding

`review_curved` (`crates/sweep/tests/review_arm_vs_reach_probes.rs`) joins a
disc slab and a boss slab at the disc's own vertex. At ε 1e-6, `f64`, four of
its unions build, pass tier 3 and are refused by the embedding question asked
of every face, `Budget { Pairs }` at 65,536, in 190 to 270 s each on this box:

| pose | pair | splits |
|---|---|---|
| r 0.05, c 0.05, boss 0.4, θ −1e-3 | disc wall `2v1` / boss `7v3` | 65,516 |
| r 0.05, c 0.05, boss 0.04, θ −1e-3 | `2v1` / `7v3` | 65,520 |
| r 0.5, c 0.5, boss 0.4, θ −1e-4 | `6v1` / `7v3` | 65,520 |
| r 0.5, c 0.5, boss 0.4, θ −1e-3 | `6v1` / `7v3` | 65,520 |

Measured with `injective`'s `bows_off` in, and with it switched off: the same four
at the same splits, so that reading does not touch them. The same poses embed or do not build
at the default ε and at 1e-12.

The thin sliver's row
(`embedwalk/a-thin-curved-sliver-holding-both-shared-edges-is-halved-along-its-length-until-its-cells-are-as-short-as-it-is-wide`)
named two of them as not traced, and took them for the band's own question,
since their cells reach 3e-6, three bands. That is not checked here: whether the
two faces stand within the band beside their edge, where a refusal is owed, or
clear of it.
