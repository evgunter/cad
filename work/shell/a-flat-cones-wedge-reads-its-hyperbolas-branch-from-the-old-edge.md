---
id: a-flat-cones-wedge-reads-its-hyperbolas-branch-from-the-old-edge
kind: issue
title: A wedge of a cone so flat that the wall carries its apex past the old edge does not shell: the hyperbola's branch is read from the old edge's middle
status: open
opened: 2026-12-29
priority: P2
cost: E
---

Found by the random outlines of PR 12174 (`shell/axial-corner-pairs`), on two
of its 150 wedges of 2 rad.

## What

A turned outline with a cone at a slope of 0.0057, at 1.18 to 1.80 m from the
axis, revolved by 2 rad and shelled by 0.05, refuses, sealed and opened at its
top:

> an edge between a cone wall and an axis-parallel cap whose moved corners do
> not bound an arc of the moved pair's hyperbola

The full turn of the same outline shells, and so should the wedge: its moved
corners are where they belong. The outline, as arcs and lines from the axis:
(0, 0), an arc about (0, -0.769653292671895) to (0.5734921963084493,
-0.25635718739346935), an arc about (0.9591590303406647,
-0.0009161587359127754) to (1.1823716829014193, -0.406089131342496), a line to
(1.7999944001836057, -0.4025533901149894), an arc about (1.7859910425462122,
0.3260629140111347) to (2.480861805952853, 0.5456817538819558), and a level
top.

## Why, by reading

`crates/topo/src/offset_axial.rs:3157` takes the branch of the moved hyperbola
that the OLD edge's middle stands beside (`arc_beside`). The wall slides the
cone's apex along its axis by about its own thickness, here 0.05, and the old
edge stands only 0.007 to 0.010 above the old apex. So the moved apex is past
the old edge, whose middle is then beside the other branch. The corner had the
same fault until `cone_side` read the side from the face's nappe.

It is not only cones this flat: in the review's random wedges (`shell/review-12174`,
n1) 9 of about 280 refuse so, with walls up to a quarter of the part, and in
all 9 the apex slides past the old edge's middle, by 1.2 to 3.8 times its
height above the old apex.

## Beside it: a steep cone's wedge at a fine tolerance

Counted by the review of PR 12174 (`shell/review-12174`, N1), and another
reading of the same edge. At a tolerance of 1.37e-12 a wedge with a cone that
leans 1e-4 to 0.1 off the axis refuses by chance. Of 2,989 such drawings main
at 1e0d0553f builds 21 that a8d9a0b579e refuses, and a8d9a0b579e 17 that main
refuses. Nearly all of the refusals are `ConicArcRead::WindowOn`, for one
2.05e-12 against a band of 1.37e-12, and one or two `EnvelopeRead::MapResidual`.
With the wall moved an ulp at a time, two of the bodies build at 27 and 29 of
40 walls. At 1e-9 none is lost. The likely cause, not traced: the hyperbola's
apex can be a kilometre off, and its parameters round at that size.

## What closes it

Not tried: the branch on the side that `cone_side` gives, with a row for a
flat cone's wedge.
