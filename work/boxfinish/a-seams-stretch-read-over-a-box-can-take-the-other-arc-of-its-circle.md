---
id: a-seams-stretch-read-over-a-box-can-take-the-other-arc-of-its-circle
kind: issue
title: The stretch of a seam between two corners, read over a box, can be the other arc of its circle than a member's
status: open
opened: 2026-12-24
priority: P1
cost: M
---

## What

`crates/topo/src/shell.rs` `along` reads which way a seam's carrier runs
between two corners by the difference of their parameters, each named on the
copy nearest the seam's middle (`Curve3::param_near`). A difference of two
names is a run only where both are short of half a turn from the middle, and
nothing checks that. A corner that a box leaves astride the point opposite
the middle is named whole on the upper copy, and the box decides the way by it.

Drawn on a unit circle, the seam's middle at 0, one corner at -2:

| the other corner | way | the arc's middle |
|---|---|---|
| a member, 0.005 past -pi | reversed | x = -0.840 |
| a member, 0.005 short of pi | forward | x = +0.843 |
| the box, -pi +- 0.01 | forward, decided | x = +0.84 |

So the box hands on one half of the circle where a member's stretch is the
other, with nothing open on the record.

**Not shown through a body.** It needs a seam within a box's width of a whole
turn, and what a shell built so is refused for later was not looked at.

## What is owed

`geom_core::period::Period::step(from, to)`: the difference as a door, the
hull of both ways round at a tie. By it the box is undecided and both members
answer as they do now. The other sites that take such a difference on a
premise stated in words take it too.
