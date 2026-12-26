---
id: two-lost-regions-that-meet-under-a-third-member-are-two-obstacles
kind: issue
title: Two members touch, a third covers the contact, and in the orders that fold it first no piece beside it cites its walls: the table turns on member order
status: closed
opened: 2026-12-24
closed: 2026-12-24
pr: 10872
priority: P1
cost: M
refs: [a-union-over-a-stepped-plate-refuses-in-the-orders-that-fold-the-plate-early, borders-records-a-join-twice-and-reads-lineage-three-ways]
---


Found by a designer of the joined-edge fork (`analysis/design-fork/borders-joined-edge`,
B.md), on main at `0ac14118f`, over all 120 orders.

## What is wrong

A union of five publishes one table in 40 member orders and another in the other
80, silently. N2 (`crates/editor-core/src/names/README.md`): every member order
names alike. All tops are at `z = 1`:

- `a` = `[0,1]×[0,1]×[0,1]` and `c` = `[1,2]×[0,1]×[0,1]`, which touch at `x = 1`;
- `d`, a U around them, `z` in `[0,1]`, plan
  `(-1,0) (0,0) (0,3) (2,3) (2,0) (3,0) (3,4) (-1,4)`: it joins the two tops into
  one parent face;
- `m` = `[0.5,1.5]×[-0.5,1.5]×[-0.5,1.5]`, which covers the contact of `a` and `c`;
- `t` = `[0.9,1.1]×[2.5,4.5]×[0.5,1.5]`, which cuts `d`'s far arm.

The top is left in two pieces, and what `m` covers is one rectangle,
`[0.5,1.5]×[0,1]`, that borders both.

| orders | the left piece cites | the right piece cites |
|---|---|---|
| 40, with `a` and `c` both before `m` | `m:x=0.50`, `t:x=0.90` | `m:x=1.50`, `t:x=1.10` |
| the other 80 | `t:x=0.90` | `t:x=1.10` |

The 40 are right: `m`'s rectangle lies between the two pieces and touches both.

## Why

In the 80, one step discards `a`'s half of the rectangle and another discards
`c`'s. The halves meet along `x = 1`, which lies inside `m`, so in no step of
those orders is it an edge of the accumulation. `Obstacles`
(`names/borders.rs`) links two lost regions through the edges and vertices that
they share, and these share none that was ever recorded.

So this is not the joined-edge defect of the two rows in `refs`: a record of what
a join removed would not hold it. The three boxes without `d` and `t` name alike
in every order, and
`a_box_over_the_contact_of_two_names_alike_in_every_order` pins them.

**Closes when** the shape is pinned in every order at one table, with `m` cited on
both sides. It is 120 orders, 244 s in a debug build, so it belongs in the slow set.

**Rides `borders-records-a-join-twice-and-reads-lineage-three-ways`** (its "Decided, and the unit"), 2026-12-24.

## Closed (2026-12-24, PR 10872)

On a plane, lost regions are linked where they touch, whichever steps lost them.
`emit_union_borders::lost_regions_that_meet_under_a_third_member_are_one_divider`
pins this shape in all 120 orders, with `m` cited on both sides. On another
carrier the gap stands
(`off-a-plane-lost-regions-are-linked-by-the-cells-they-share`).
