---
id: two-discs-that-touch-refuse-a-block-if-the-plate-that-joins-them-is-united-last
kind: issue
title: A solid of two discs that touch refuses a union, a cut and an intersection with a block if the plate that joins the discs was united last, and builds all three if it was united second
status: open
opened: 2026-12-26
priority: P1
cost: M
---

## Finding

Measured at ε 1e-9 on the branch of PR 11369, which changes nothing in the
Boolean. Every piece stands from z = 0 to 1. Two discs of radius 0.5 about
(-0.5, 0) and (0.5, 0), each of two half circles with its corners on the x axis,
touch along x = y = 0. The plate -0.75 ≤ x ≤ 0.75, -1.5 ≤ y ≤ -0.25 joins them. The
solid is the same whichever is united last (volume 3.178097, 8 faces).

| the block | the plate last | the second disc last |
|---|---|---|
| -1 ≤ x ≤ 2, 0 ≤ y ≤ 1 | `∪`, `−` and `∩` each refuse, `CarryRefused` | 5.392699, 2.392699, 0.785398 |
| -0.3 ≤ x ≤ 0.3, -0.1 ≤ y ≤ 0.1 | `∪` refuses, `Escalated` | 3.179439 |

The first says "record 2's cells do not meet where the op put them nor on a cell
the op removed, and the op moved neither whole" (`CarryRefusal::Stale`). Record 2
is the pair of round walls. The second says "how two corners of the two solids
overlap where they meet is undecided: margin 0e0".

With the discs' corners at their least and greatest y, both orders build all of
it, at the volumes on the right.

## What parts the two orders

The records and the cells at the touch. With the plate last, the discs' own union
recorded two vertex pairs and the pair of walls, and the plate's union carried
them: two vertices stand at each end of the line. With the disc last there are two
edge pairs and the pair of walls, and no two vertices there.

So a wall of the block that runs across the line, through both vertices, ends on a
carried record in the one solid and not in the other. Which reading calls the
walls apart after the cut is not traced, and neither is the zero that the second
refusal leaves undecided. They may have two causes.

**Not the cell that a point is placed in.** The Boolean's readers record a contact
by the one cell of a face that they are handed. With the placement made to name
another cell wherever a face holds the point in more than one, 452 scenes of this
kind and others gave each the same answer (PR 11369).

Seen in 7 of 480 random scenes built several ways round. No scene gave a wrong
volume.

P1: every operation on an ordinary solid may refuse by the order in which it was
built, but it takes a tangent touch with corners at it.
