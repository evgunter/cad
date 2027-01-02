---
id: a-ball-is-shown-clear-of-a-spline-wall-over-a-box-that-holds-a-member-it-is-not
kind: issue
title: A ball is shown clear of a spline wall over a box that holds a member of which it is not shown
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P1
pr: 11172
---

`spline_region::none_within` quarters a wall's cells until each is past the ball or
too small to go on. Since PR 11808 a cell is sized over a box by the greatest that a
member's can be (`spline_trim::Patch::extent`). A member's own cell can be smaller, so
its walk stops one cell sooner and refuses, where the box's goes on and answers off
cells that this member never reads. Found by the review of PR 11172 (its M1), whose
first size was the same.

**Measured** with main's size and main's reading of the radius, over 1,600 balls whose
radius is drawn where the walk stops: at ε 1e-9 and at 1.37e-12, 6 of 402 boxes shown
clear hold a member that refuses, and at 1e-6 8 of 393, 2 of them with the middle
member's record. A box so read certifies wrongly. No wrong solid is known to come of
it.

## Closed (PR 11172)

A cell's size is the least that a member's can be, so a walk stops where some member's
may. None of 629 boxes shown clear at 1e-9 holds a member that refuses, nor any of 604
at 1e-6. Row:
`spline_region::member_rows::a_ball_whose_walk_stops_within_the_box_holds_its_members`,
red with the greatest size.
