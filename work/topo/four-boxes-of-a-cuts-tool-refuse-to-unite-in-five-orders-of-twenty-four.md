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

Measured at the kernel's own door (`crates/topo`, no document), at ε 1e-9 and
1e-6.

**It refused, and main cured it after this row was filed.** On main at
`0e107374317`, just before the row, the same five orders refuse, and the same
seven with the low `d`. At `f563aab9b16` all 24 build, of both. The cure is
`2650ee2a8c5`, "The fuse of a cut's tool is told how the walls beside a seat
lie", in PR 11556. It merged on the day that the row was filed, for two plates
with rounded corners. **With that one change taken out of
`f563aab9b16`, the same five and seven orders refuse again**, at both ε, with
the same finding (`LoopRoleInverted`). So it is the cause and no accident of
another change.

**The cause.** A cut unites its tool's parts first, two at a time, and no step
decides anything itself: how every two parts stand is read beforehand
(`tool_parts`, `crates/topo/src/boolean/nary.rs`). For two parts with a seat on
record, only the seat was handed on. But `b` and `c` are also flush: the
underside of `c` goes on from the underside of `b`, in one plane, across their
seat. The step that joined them was not told so.

**Where the five part from the other nineteen.** In each, `a` and `c`, which
do not touch, are both united before `b` joins them. That holds of eight orders,
and no other order refuses. Of the eight, acbd builds with either `d`, and dacb
and dcab build with the tall one.

**Where the wrong state first arises** is that step's merge of flush faces. The
undersides of `b` and `c` become one face, on the plane record of `a`'s top,
which faces up. In acdb and cabd the merged face keeps the key of `c`'s and its
sense along that record, so it faces up too, and the gate refuses it. In acbd
and dacb it keeps `b`'s key and is right. The other orders were not read. That
the merge can do this untold is a fault of its own
(`a-merge-that-is-not-told-two-faces-are-flush-keeps-the-sense-of-the-other-chart`).

## Done when

The four unite in all 24 orders.
