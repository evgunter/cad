---
id: a-budget-spent-before-the-walk-names-the-first-pair-not-the-one-that-spent-it
kind: issue
title: A decision budget spent before the walk refuses the first pair on the list, not the pair whose part asks spent it
status: open
opened: 2026-12-23
priority: P3
cost: E
---

## Finding

`clearance::Sweep::run_at` asks each pair's part distances
(`part_distance::ask`) while it seeds the walk, and the walk's work bound
counts those decisions too. Where they alone pass the bound, `walk` finds it
spent at its first task and hands every task to `Bound::overflow`, which
names the first. The refusal then blames a pair that may have cost nothing.

Measured on `embedgate/merge-main-3`: the prism of
`band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole`
refuses `Budget { Decisions }` on `1v1`/`3v1` with no cell split. Four part
distances spend 68M of its decisions, against a bound of 67.1M (2^26): `1v1`
and `2v1` against each of `3v1` and `7v1`. The first pair on the list
happens to be one of the four here, and the cheaper kind at that.

## What would settle it

The refusal names the pair that spent the most, or says that the budget went
before any cell was read.
