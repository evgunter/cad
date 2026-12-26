---
id: a-loft-whose-wall-seam-turns-from-convex-to-concave-refuses
kind: issue
title: a loft whose sections match in count refuses where the edge between two walls turns from convex to concave along its length
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P1
cost: H
---


## Finding

Found by the lane of PR 9820 while following a loft's refusals to a body.
Three sections, in this order: a circle of radius 1 split into 6 arcs, a
regular hexagon of circumradius 1, and the square of side 2 drawn as a
path with 2 added points, all started at the corner at -3π/4. The counts
agree, the skin is built, and the body is refused at rest:

> the loft assembly refused: the lofted body is not a finished body: faces
> meet badly at an edge (4): along an edge, the faces meet at a convex
> corner at sample 7 and a concave one at sample 6, so they turn tangent
> between them, too near to classify. Recourse: move the geometry so the
> faces meet either clearly creased or clearly smooth

The arm is `MixedStations::Sign { convex: 7, concave: 6 }`
(`crates/geom-brep/src/dihedral.rs`), printed four times with the same
samples.

**To reproduce:** `three_sections_of_different_counts_come_to_one`
(`crates/editor-core/tests/a_loft_refusal_asks_for_what_the_loop_can_take.rs`)
with its hexagon's radius set from 0.7 to 1.0. The test uses 0.7 to avoid
this, and says so. That test file left the tree with the refusal it was about: `git show f89a44d0aeb:<that path>` has it. The
outlines build the same through `in_order`.

**How far it reaches:** a throwaway probe over hexagon radii 0.7, 1.0,
1.3, 1.6 and 2.0, four start angles and four section orders built all 16
at 0.7. At each other radius at least one order was refused; it recorded
only that, so those may not all be this arm.

Not checked: that the edge is the seam between two neighbouring walls,
which is the lane's inference, since the refusal does not say which edge;
and whether two sections alone reach it.

## Why it matters

A circle to a hexagon to a square is an ordinary duct or handle. The
person has done all the loft asked of them. The refusal does not say which
edge it means, and "clearly creased or clearly smooth" is not something
they can aim for by moving a section.

## The question

An edge whose two faces pass through tangency at one point has no one
dihedral sense. Either such a body is one the kernel should hold (the edge
split at the tangent point, or its sense read along it), or the loft
should say, before the body is built, where its walls do this and what
would avoid it.

## Met again in an exploratory drive (2026-12-23)

Two sections alone reach it, and by following the loft's own advice
(`drive.rs`, main at `0561d22df`). A 40 × 30 mm rectangle and a circle refuse, and the refusal says to
write the circle as a split circle of 4 arcs. Done, with a radius of 8 mm and
the sections at the default 10 mm apart, the loft is refused with this row's sentence, printed
four times (samples 5 and 6, 6 and 7, 5 and 6, 6 and 7).

What was wrong was the circle's phase. At 0 its joints stand on the axes and
the rectangle's corners do not, so the walls twist; at −135 deg the loft
builds. The message names neither the phase nor a twist, and "clearly creased
or clearly smooth" did not lead there. The advice to split the circle could
give the phase that meets the other section's first corner.

```
window 1280 800
settle
click "Add"
click "New profile"
settle
click "m"
click "mm"
click "Add rectangle loop"
settle
click "width = "
type "40"
key Enter
click "height = "
type "30"
key Enter
settle
click "Add"
click "New profile"
settle
click "Add circle loop"
settle
click "Add"
click "Loft tool…"
settle
clickat 325 416
settle
clickat 422 456
settle
click "Commit loft"
settle
clickat 300 142
settle
click "circle"
click "split circle"
settle
click "radius = "
type "8"
key Enter
settle
dump
```

## Closed (2026-12-24, tracker clean-up): merged into `the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam`

Both rows ask what the loft door does with a wall seam whose dihedral changes sign along its length. The survivor is older, holds the two remedies and is cited from EMBEDSMOOTH; the reproductions here moved to it.
