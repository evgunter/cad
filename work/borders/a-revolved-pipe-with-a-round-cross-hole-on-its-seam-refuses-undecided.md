---
id: a-revolved-pipe-with-a-round-cross-hole-on-its-seam-refuses-undecided
kind: issue
title: A revolved pipe refuses a round hole through both walls along its sketch plane: where a section runs across a face is undecided
status: closed
priority: P0
cost: M
opened: 2026-12-25
closed: 2026-12-25
pr: 11206
---

## What a user meets

A pipe made as one full revolve (radius 1, height 2, bore 0.55), less a
round pin that goes through both walls along the plane the pipe was drawn
in, so that the revolve's seam stands dead on the middle of the hole. The
subtract refuses:

> where a section runs across a face is undecided: margin 2.66e-9 lies
> inside the ambiguity band

P0: a cross-drilled pipe is a normal verb on normal geometry, a revolve puts
its seam in its sketch plane, and exact symmetry is what people draw.

## Measured

`f64`, the default ε, through Python, on `d5f57c120d`
(`borders/ring-through-a-wall`, main merged in). It refuses at a pin's
radius of 0.05, 0.1, 0.2 and 0.3. With the seam 4 degrees off the hole's
middle it builds, as it does with the pin across the sketch plane.

It is not
`a-cylinder-with-a-slot-through-it-refuses-when-its-seam-is-in-an-opening`,
found beside it: that one is `RingHomingAmbiguous`, and builds a round bore
at 4 degrees off.

## The cause

The one of `a-cylinder-with-a-slot-through-it-refuses-when-its-seam-is-in-an-opening`:
no point on the piece left lies off the new piece, and the paths that are
left to ask run along the round edge in the tolerance band. The two
openings are also mirror images across the axis, so from the new piece's
boundary every path to the middle of an edge grazes the hole or meets a
corner of it, and a path has to arrive off the middles too (PR 11206).

## Done when

The pipe builds at every radius of the table, with one volume wherever the
seam stands, in each member order.

## Done

PR 11206. Rows: `crates/sweep/tests/a_wall_drilled_through_its_seam.rs`.
