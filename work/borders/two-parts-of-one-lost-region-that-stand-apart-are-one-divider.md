---
id: two-parts-of-one-lost-region-that-stand-apart-are-one-divider
kind: issue
title: Where a region was lost from merged tops, two members' parts of it that stand apart are still read as one divider
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: M
---


Left by the unit that reads a region lost from merged tops by the part each member
holds. Main names this shape wrong in all of the 40 orders.

## The shape

Blocks, `[x] × [y] × [z]`:

- `b = [0,4] × [0,3] × [0,2]`, `c = [4,6] × [0,3] × [0,2]`, `d = [6,9] × [0,3] × [0,2]`,
  `k = [0,9] × [3,5] × [0,2]`: one top at `z = 2`;
- `a = [2,7] × [-1,3] × [1,3]` covers all of `c`'s top and a part of `b`'s and of `d`'s;
- `e = [7,8] × [-1,6] × [1,4]` divides what is left.

`c` holds nothing of the finished top, so the face that is divided is `b`'s, `d`'s and
`k`'s. It lost `[2,4] × [0,3]` of `b`, and of the others `[6,8] × [0,3]` with
`[7,8] × [3,5]`. The two stand 2 apart, and the first borders the large piece alone.

- Right for the large piece: `a:y=3` and `e:x=7`.
- Read: `a:x=2` as well, in 20 of the 40 member orders run, silently. The orders that
  are right are those in which no step lost `b`'s and `d`'s parts together.

## A second cause

The same, but `d = [5,9] × [0,3] × [0,2]`, so that it overlaps `c` under `a`. The parts
of `b` and `d` still stand apart, 1 now, and the right names are the same. Main names
all 60 orders run wrong. Here 28 of the 60 cite `a:x=2` too many: 16 by the cause
above, and 12 because two *different* regions are taken to touch. `d`'s region shares
area with one that `b` and `c` held between them, but only where `c` held it.

## Why

`Obstacles::plane_walls` (`crates/editor-core/src/names/borders.rs`) counts a discard
as one obstacle, with what every member of the parent holds of it (`part_of`). Each
member's part should be one of its own, linked to the others where they touch, and a
part in several pieces should be several.

Whether two parts touch is read off their outlines (`topo::HeldPart::touches`), which
do not show one part that lies inside the other. Between two regions that case is
taken for a touch wherever the regions share area, whoever's area it is
(`Obstacles::touch`), which is the second cause. Within one
region that would always hold, so the cure needs the question answered: a point of one
part's outline read against the face that holds the other, which the fold has at the
step and the end pass does not.

## Closed (2026-12-26)

Each member's part of a lost region is an obstacle of its own, joined to another where
their outlines meet or where one holds a point of the other (`HeldPart::touches`), which
answers both causes. A part carries the region and the member's face that hold it, so
the end pass reads a point against them, and the guess by shared area is gone.

Both shapes above, and the second with `b` and `k` as one L, are right in every order run
(60 each), and the L is pinned:
`two_parts_of_one_lost_region_that_stand_apart_are_two_obstacles`. One member's part that
is in two pieces is still one obstacle
(`one-members-part-of-a-lost-region-in-two-pieces-is-read-as-one-divider`).
