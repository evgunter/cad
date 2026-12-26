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

## Read 2026-12-26 (nothing run)

Which reading refuses, for the first refusal: the words are
`BooleanError::CurvedPierceUnsupported` with no `trim`. The seam is a straight
line tangent to the pin's cylinder with both ends clear outside it, so it likely
comes from `curved_face_arm` (`crates/topo/src/boolean/reduce.rs`), its arm for
two positive ends. There `wall_crossing` answers `SpanVerdict::Unsettled` for a
tangency, and the arm raises the frontier. The same answer is deferred to the
fragments (`CurvedEvent::Deferred`) where one of the edge's faces is certified to
lie on one side of the pin's surface (`covered`). The pipe's two wall faces beside
the seam cross the pin, so likely neither is.

The arm is a line's against any cylinder or sphere and knows nothing of seams,
so a drawn straight edge that grazes a pin the same way likely refuses alike. The
second refusal of the table has other words and was not traced.

## A round edge that touches a wall refuses alike (2026-12-26, CPAIR, PR 11526)

The reading above holds past lines and past seams. On main `3dbc1d86467` to
`d37af72d83e`, `f64`, ε 1e-9: a donut about `y` (`R` 1.5, `r` 0.5) whose two profile arcs meet
at the tube's top and bottom, so that it has a circle of radius 1.5 for an edge
at `y = ±0.5`.

| partner | the touch | answer |
|---|---|---|
| a cylinder of radius 1.7 along `y`, `y` −1 to 1, 0.2 aside in `x` | both circles touch its wall from inside at `x = −1.5` | all six ops refuse `CurvedPierceUnsupported`, `trim: None`, at that edge and wall |
| the same, 0.2 aside in `z` | the same, at `z = −1.5` | the same |
| a cone of radius 2 at `y = −1` and 1.2 at `y = 1`, 0.1 aside in `x` | the upper circle touches its wall from outside at `x = 1.5` | the same |

**It is the edge's touch, and not the bodies'.** The two surfaces cross there,
90° apart at the cylinder and 68° at the cone. With the profile's arcs meeting 45° off the top, the
same solid in the same place builds at both partners: the unions are 20.527748414
(cylinder) and 19.722538058 m³ (cone) in both orders, and each adds up with its
intersection. So does the donut as first drawn with the cylinder 0.1 or 0.19
aside, and the cone 0.05 or 0.15.

**The band stays P1.** The dimensions are round ones that a user would type, but
the refusal is at one exact placement, a hair to either side builds, and it names
a recourse that works. A body whose place follows from a constraint (a ring set
flush inside a wall) stands there by design, and one asked for would make it P0.
