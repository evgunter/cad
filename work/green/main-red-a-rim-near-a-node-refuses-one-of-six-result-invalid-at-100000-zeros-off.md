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

**Not read:** the findings inside `ResultInvalid`, whether the test is red at
1e-6 and at the least ε, and which change brought it.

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

## Read at every ε (GREEN, lane B, round 14)

On main `ad477898b2b`, with a print of each refused cell:

- **1e-9:** the pose is `d = 1·√escalate` (1e-4). `A ∖ B` refuses `ResultInvalid { NotFinished }` with two findings, both `EdgeIntoCornerUnparted` on edge `EdgeKey(19v3)`: at `VertexKey(11v1)` into `FaceKey(3v1)`, margin −4.99999999581e-9, and at `VertexKey(12v1)` into `FaceKey(6v1)`, margin −9.99999997912e-9, each `InBand` on `topo::TiedVertexRead::IntoCornerBend`. The two margins sit at half the band's `escalate` and at the whole of it.
- **Least ε (1.37e-12):** the same pose, `d = √escalate` (3.70e-6), the same cell and the same two findings, at margins −6.85e-12 and −1.37e-11: again half of `escalate` and the whole of it.
- **1e-6:** stops earlier, at `OneCapPast, 94.87 zeros off` (`0.03·√escalate`), whose cells answer by order, `[ArcTangent, ArcInBand, ArcTangent, ArcInBand, ArcTangent, ArcInBand]`. The 12-28 nightly had this same 1e-6 failure, so it is older than this row's.

In the 12-28 nightly (`2d867c8eb8`) the test passed at the default and least ε.
