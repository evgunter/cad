---
id: main-red-a-rim-near-a-node-refuses-one-of-six-result-invalid-at-100000-zeros-off
kind: issue
title: Main red (slow set): bisector_nodes' rim near a node, at 100,000 zeros off, builds in five of six cells and refuses A less B ResultInvalid
status: open
opened: 2026-12-29
priority: P1
cost: M
refs: [main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446, a-seam-near-a-node-on-a-rim-refuses-by-sweep-order]
---

## Finding

`sweep::all`
`bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`
(`crates/sweep/tests/bisector_nodes.rs:667`, slow set) is red on main
`9d6cc2903a` at ε 1e-9:

```
RimVertexBeyond, 100000 zeros off: every operation and order answers alike:
[Built, Built, Built, Built, Refused(ResultInvalid), Built]
```

The fifth cell is `A ∖ B`. So a boolean ends in a body its own finish
refuses, at a pose far outside the band, where the other five build. The row
stops at the first pose that fails, so later poses were not read.

Read in a tree whose one change logs main's embedding question at each finish
and refuses nothing. Main's nightly at `b5f71c32d3` has the same test red at
the default ε; its message was not read.

It is red at the other two ε too (read 2026-12-29, on the two-nets branch,
the same with that branch's reading turned off). At 1.37e-12 it is the same
pose, 2701716 zeros off, and the same cell. At 1e-6 an earlier pose stops it:

```
OneCapPast, 94.86832980505139 zeros off: every operation and order answers alike:
[ArcTangent, ArcInBand, ArcTangent, ArcInBand, ArcTangent, ArcInBand]
```

**Not read:** the findings inside `ResultInvalid`, and which change brought it.

## The rows beside it

- `main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446`
  (ONEROUND, closed 2026-12-26 by PR 11608) had the same test red for other
  reasons: poses at the band's edges, a fault at the join, and stale pins.
- `a-seam-near-a-node-on-a-rim-refuses-by-sweep-order` (TANG, open) is not
  this: its cells are 1 to 10 zeros off, in band, and each refuses with a
  typed `Escalated`, by operand order. None ends `ResultInvalid`.

## Reproduce

```
cargo nextest run --profile ci -p sweep --ignore-default-filter \
  -E 'test(a_rim_near_a_node_answers_alike_in_either_operand_order)'
```
