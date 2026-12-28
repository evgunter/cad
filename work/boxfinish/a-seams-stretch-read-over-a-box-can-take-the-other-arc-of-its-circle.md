---
id: a-seams-stretch-read-over-a-box-can-take-the-other-arc-of-its-circle
kind: issue
title: The stretch of a seam between two corners, read over a box, can be the other arc of its circle than a member's
status: closed
opened: 2026-12-24
closed: 2026-12-25
pr: 11017
priority: P2
cost: M
branch: boxfinish/a-pick-off-the-record-holds-for-every-member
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

**Not reached through a body**, by the code. The shell asks `along` first for
the whole seam, from its one end to its other. The two ends stand the same
way off the point opposite the middle, so a box that leaves the first end
astride it reads both on the upper copy, and the gap is undecided or runs
backwards both ways: the shell refuses (`ShellRead::SeamStretch`, or no
stretch). Every corner asked for after that is decided strictly inside the
seam on both copies (`strictly_inside`), so it is not astride.

A ring with a slot along its outside, its wall opened, shells at `f64` with
the slot 0.5, 0.1, 0.01 and 0.001 of a radian wide. Over a box of the slot's
width the profile refuses first at `Interval` (`Gate::ArcStartOnCarrier`), so
no box was brought to the shell. The symbolic scalar was not tried.

## What was done

`geom_core::period::Period::beside` is where the shorter way round from a
parameter ends: the hull of both ways round where a box stands astride half a
turn. By it the box above is undecided and both members answer as they did.
The other sites that read a step between two places, of a direction that
nothing decides, take it too: an edge's window on its carrier, a blend's
cut-off arc, and an end that an offset moves. At none of them was a box shown
to read wrong.
