---
id: a-first-order-zero-off-a-cells-middle-at-a-collapsed-side-ends-at-the-budget
kind: issue
title: A spline wall whose S_t is zero at a point of its collapsed side that is no cell's middle splits to the pair budget, where the order is not enough at any depth
status: open
opened: 2026-12-20
priority: P3
cost: M
refs: [9654, a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate]
---

## Finding

Found by both reviews of PR 9654 (R1's P4, R2's zero at r = 0.3). Disclosed by the PR and
unscheduled until now.

At a spline face's collapsed side, the blow-up reads a cell's `D` (`crates/topo/src/injective.rs`,
`parted_at_collapse` and `monotone_blown`). Where `S_t` is zero at a point of the side, no cell
holding that point decides a sign of `D`. `unled_at_collapse` reads `S_t` at the side at one point
only, the middle of the cell's reach along it. There it refuses `CollapsedChart`.

A zero anywhere else is no cell's middle at most depths. So the pair splits at every depth, and the
walk's budget refuses it (`Budget`) rather than naming the collapse.

`[topology.tiers]` reads such an order as not enough at any depth: "An order is not enough where its
derivative's enclosure holds zero at a point of what is shared. No smaller cell holding that point
changes that." The refusal is honest either way; it is the wrong family, and it costs the pair budget.

## Measured

- R1, P4: a zero of `S_t` at r0 = 1/3, 1/2 and 3/8, at depths 2 to 7, on both arms. It never
  certifies. It refuses `CollapsedChart` only where the zero lands on a middle (3/8 at depth 2), and
  splits everywhere else.
- R2: a zero at r = 0.3 answers `Split` or `None` at depths 2, 3, 5 and 8.

## What would settle it

Read the side's whole reach in the cell, not its middle: an enclosure of `S_t` over the side's
segment in the cell, a degenerate rectangle `rect_jet` does not read today. Refuse where it holds the
zero vector and no strict sub-segment excludes it.
