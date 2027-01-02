---
id: four-boxes-of-a-cuts-tool-refuse-to-unite-in-five-orders-of-twenty-four
kind: issue
title: A cut whose tool is four boxes refuses in 5 of the 24 orders: a flat face's boundary runs the wrong way round
status: dispatched
opened: 2026-12-29
priority: P1
cost: M
---

## What a user meets

A cut by four plain boxes, put together as an `Assemble`. In lengths of one:

| part | `x` | `y` | `z` |
|---|---|---|---|
| a | 3..4 | 1..3 | 1..3 |
| b | 0..4 | 1..2 | 3..4 |
| c | 0..1 | 2..3 | 3..4 |
| d | 0..2 | 3..4 | 1..4 |

`b` stands on `a`, `c` closes the gap from `b` to `d`, and no two overlap. In the orders
acdb, adcb, cabd, cadb and cdab the cut refuses: "fusing the cut's resting tool pieces
into one material refused: the Boolean's result is not a finished body, so no body is
returned: a flat face's boundary runs the wrong way round (its outline and holes are
swapped, or the face is inside-out). There is no way through: this is a kernel defect or a
damaged file; report it". In the 19 others the four unite. Where the block stands does not
matter. A cut by the `Union` of the four builds.

With `d` as `x` in 0..2, `y` in 3..4, `z` in 3..4, seven orders refuse. With `a` only as
wide as `b` (`y` in 1..2) none does, and with any one of the four left out none does.

P1: a refusal that calls itself a defect, on boxes, by the order of the parts.

## Why

Not traced. In each of the five, `a` and `c` are united before `b`, which joins them.
The text is `crates/topo/src/validate.rs`'s, and the fold is the one that `[topo.cut-material]` (`crates/topo/README.md`) describes.

## Done when

The four unite in all 24 orders.
