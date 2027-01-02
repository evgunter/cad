---
id: a-third-member-that-cuts-a-notchs-tip-names-it-by-the-order
kind: issue
title: An intersect with a notch that touches a top, and a third member that cuts the notch's tip, names two vertices otherwise in some orders of the members
status: open
opened: 2026-12-26
priority: P1
cost: M
---

## What a user meets

Three blocks intersected: a saved name of a point on the notch's tip is found no more
after the members are reordered. Nothing refuses.

- `P`, the block `[0,8] × [0,6] × [0,2]`;
- `Q`, the notched block over y in `[-1,7]`, on the polygon in x and z
  `(-1,-1) (2,-1) (3,2) (4,-1) (9,-1) (9,3) (-1,3)`, whose tip lies in `P`'s top;
- `T`, the block `[-1,9] × [2,8] × [-1,4]`, whose side `y = 2` cuts the tip.

At (3, 2, 2) the result has two vertices. With `P` first or second they are two
`EdgeCrossing`s. With `P` last they are one tied name, "the part of the crossing where
the notch's edge leaves `T`". `T` over y in `[0,8]` does the same.

Found and demonstrated by the review of PR 11356: 29 of the intersects of three or four
members that it drew. Main refused these orders before that PR, as
`an-intersect-with-a-notch-whose-tip-meets-the-top-refuses-in-one-order`.

**Main had the same disagreement elsewhere before it**: 33 intersects and 8 cuts of the
drawn scenes, and the scene above with the notch over y in `[1,5]`, where three of the
orders built and gave names that differ.

**A pocket's floor in place of the top** (review of PR 12287, which lets these build):

- the block `[0,8] × [0,6] × [0,3]` with a pocket `[1,7] × [1,5]` from `z = 1`, a groove
  whose tip runs along `x = 3` in the pocket's floor, and a third block that ends at
  `y = 3.3`: two orders of the six tie two vertices at (3, 3.3, 1), and the other four
  do not;
- a round pocket and a third block that ends beside the tip, at `x = 3.7`: two of the
  six orders give another table.

P1: names must not follow the order of the members
(`crates/editor-core/src/names/README.md`, N2).

## Why

Not traced. The reviewer's likely cause: where `P` comes last, the step before made the
point as a crossing of `Q` and `T`, and the last step reads that vertex as an operand's
own and keeps its name. N1 says that a name is never a fold step's.

A draft of a cure is on the branch `borders/a-notchs-tip-a-third-member-cuts`, not compiled:
the union reads each vertex of a tie that a step made on the finished body, one at a time,
unless one of them is a member's own corner. It has rows for these scenes. It would rename
ties that read alike in every order today, so list the changed names before it lands.

## Done when

The six orders give one table, each name in one place, for both `T`s and for the notch
over y in `[1,5]`, and so do the other intersects and cuts that the review drew.
