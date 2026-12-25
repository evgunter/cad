---
id: a-pipes-seam-that-grazes-an-off-axis-pins-side-refuses
kind: issue
title: A revolved pipe refuses a round pin set off its axis by its own radius when the seam grazes the pin's side
status: open
opened: 2026-12-25
priority: P1
cost: M
---

## What a user meets

A pipe made as one full revolve (radius 1, height 2, bore 0.55), less a
round pin of radius 0.2 that goes through both walls at mid-height, its
axis level and 0.2 aside of the pipe's. The pin's side then touches the
half plane that holds the seam, so the seam grazes the hole's edge. The
subtract refuses:

> an edge of the first operand touches or crosses a curved face of the
> other operand away from that face's edges, and the Boolean cannot yet
> settle where or whether it passes through. Recourse: move the geometry

The seam is no part of what the user drew. With the pin 0.1 aside, or on
the axis with its seams rolled, the same pipe builds at every seam tried.

## Measured

`f64`, ε 1e-9, on main `3d0e66187b`. The seam's angle is in degrees from the
hole's middle; the roll turns the pin's own two seams about its axis, from
level with its axis.

| Seam | Roll 0 | Roll 0.3 rad | Roll π/2 |
|---|---|---|---|
| 0, 180 | refuses as above | refuses as above | refuses as above |
| 4 | 4.263451524051 | 4.263451524051 | another refusal |

The other refusal: "where a section runs across a face is undecided:
enclosure [3.69e-11, 4.81e-7] cannot be classified against the ambiguity
band (1e-9, 1e-8)". There no seam grazes the pin.

The poses are the `pipe off .2` lines of `probes/borders-pipe-seam` on the
branch `borders/a-round-hole-on-the-pipes-seam-probes`.

## Not known

Which reading refuses in either case, and whether the second is this fault
or another. The union and the intersection were not tried.

It is not `a-revolved-pipe-with-a-round-cross-hole-on-its-seam-refuses-undecided`,
where the seam runs through the hole's middle and the refusal is a hole
loop's re-homing.

## Done when

The pipe builds at each seam of the table, with the one volume, or refuses
with a reason that names what the user drew.
