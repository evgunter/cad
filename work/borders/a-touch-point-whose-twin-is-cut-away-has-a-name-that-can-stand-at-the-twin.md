---
id: a-touch-point-whose-twin-is-cut-away-has-a-name-that-can-stand-at-the-twin
kind: issue
title: Where a block leaves one of the two points at which equal rods touch, its name can stand at the other point after the block moves
status: open
opened: 2026-12-29
priority: P1
cost: M
---

**Found and measured by the review of PR 12230**, ε 1e-9: two equal rods that cross square, turned 0,90 or 90,0 (the
degrees of the z rod's seams and of the y rod's), and a block that keeps one side of them, its face 0.3 off the middle.
The point that is left has one untied name. Move the block to the other side, and the same untied name stands at the other point. A selection of the
first point goes to the second and nothing says so. Main does the same in the orders that it builds.

At 0,0; 0,45; 45,0 and 45,45 the name differs between the two sides. So it does in every pose tried where the block's
face runs through the middle, since each side then keeps another half of a wall.

**With rods that are each revolved whole it is the ordinary case**: at 0,0; 0,45; 45,45 and 30,70, in three orders of
the members each, the two points tie, and the one that is left has the same untied name on either side. That was run on
that PR's code and not on main.

`two_equal_rods_that_cross_square_name_where_they_touch::a_block_moved_to_the_other_side_carries_a_name_across_at_a_quarter_turn`
pins today's behaviour for drawn rods.

## Why

With both points kept, the seams that meet there read alike from each, and the two are one tied name. Which of the two a
seam's name means is said by nothing in it. With one point cut away the name is held by one vertex, and is written as
unique.

## The question

Whether a name says which of two touch points it means, and by what: a proposal of its own, for Ev.

## Done when

After any move of the block, the name of the one point resolves to that point or refuses.

The scenes: `zn_gen.py moves`, read by `zn_moves.py`, in `review-probes/names-12230/` at `17f7feec605` on
`doors/lists-keep-their-entries-review`.

## How common

Counted at `b73299c1a8c` over 38 everyday parts, each with its rods extruded and then revolved: the corners with an
untied name that fits another place of what it cites, taken uncut. 2 of 576 extruded and 6 of 468 revolved, all on a
shaft that is cut through its cross hole and then cut again. 17 corners were not read.
