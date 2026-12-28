---
id: a-newton-toward-a-touch-reads-a-crossing-at-a-tight-tolerance
kind: issue
title: A cup 600 mm long with leaning rounded corners often cannot be shelled, and one 2 m long never, because a touch of two moved faces is read as a crossing short of the corner
status: closed
opened: 2026-12-24
priority: P1
cost: M
refs: [a-box-with-rounded-bottom-edges-cannot-be-shelled-open]
closed: 2026-12-25
pr: 10829
---


## Finding

A prism over a triangle, a hexagon or a kite, about 40 mm across and 30 mm
high, with **some** of its bottom edges rounded at 4 mm, so that a round ends
on a wall that it does not meet at a right angle. Shelled closed or open at
the top, at 0.5, 2 or 3.5 mm, with the tolerance at 1e-12, all 24 refuse:

> a face could not be offset inward: two edges move one corner of the face to
> points 1.4e-10 m apart, so the corner has no one place to go. There is no
> way through yet

The gaps run from 1.2e-11 to 1.4e-10 m. At 1e-9 and at 1e-6 every one builds
to the right volume. With every bottom edge rounded they build at 1e-12 too,
and so does an L with a right-angled pair rounded. Main at `5b746cae8`
refuses the same 24, to the same digits.

The size of the part against the tolerance is what counts, so the default 1e-9
is not safe either. A cup with four leaning corners, 1.5 times as long as wide,
walls drafted by 2, 5 or 15 degrees either way, corners rounded at a fifteenth
of its length, floor sharp and rounded, opened at its flat mouth at two
thicknesses, 24 cups for each length, `f64`, default tolerance:

| length | cups that shell |
|---|---|
| 60 mm, 200 mm | 24 |
| 600 mm | 12 |
| 2 m, 6 m, 20 m, 60 m | 0 |

At 60 m the two readings of the corner part by 1.4e-8 to 7.0e-6 m.

## Where it comes from

`analytic_root` in `crates/topo/src/offset_derive.rs`. The round's end on the
oblique wall is an arc of an ellipse, which touches the floor's offset at the
corner. The Newton along it is running at a double root, where each step only
halves the distance. Its guard reads the sine between the arc and the floor
at each iterate and stops at one that is within the tolerance. Traced on the
hexagon at 0.5 mm, the sine is still 4.7e-9 at the 25th and last iterate,
which at 1e-12 reads as a crossing. The point is then about 1e-10 m short of
the corner, and on the floor to the last digit, because a touch leaves the
surface as the square of the distance. So the touch is served as a root, and
the corner's other edges, which are placed exactly, disagree with it.

At 1e-9 an iterate's sine falls within the tolerance first and the touch is
passed over as one, which is right.

Near the touch the surface's own rounding can also throw the last step off, so
that the Newton's end is not on the surface to the tolerance either.

What a person reads depends on the size. At 0.6 and 2 m the refusal is mostly
"whether the offset face and its edges land where they should is undecided", or
an edge whose description does not certify. The text above, two edges that move
one corner apart, comes at 20 m.

## What `shell/touching-newton` changes

Where the Newton ends, and before its end is read as a root, `analytic_root`
asks `geom_brep::curve_face::pose` whether the carrier touches the surface
there, and takes a touch as a graze. The stretch it asks over is centred on the
Newton's end: a line's reach that levers the graze, and a conic's whole turn. The
edge's own span would not do, because the move can carry a touch past the
edge's end.

With it every cup of the table shells, 60 mm to 60 m, sharp floor and rounded,
and so do the prisms, at 1e-9, at 1e-6 and at the least tolerance, 1.37e-12.
Rows: `shell_drafted_cup`, `shell_part_rounded_prism`, and
`offset_derive::graze_reach`.

A dip through the surface that is no deeper than the tolerance ε now reads as a
touch, where the Newton gave one of its two roots. How far those stand from the
middle of the dip goes by the dip's own radius along the edge, `√(2·R·ε)`, and
not the part's: for a line at an angle `a` to a cylinder's axis `R` is
`r / sin² a`, without bound as the line comes to lie along the wall. A miss by no
more than ε reads as a touch too. No body in the suites has either.

`pose` does not name every touch. The one that a part is known to need has its
own row, `an-ellipse-that-touches-a-round-it-ends-on-is-read-as-a-crossing`.

## Done when

A carrier that touches a surface is read as touching it at every tolerance
the kernel takes, where `pose` has a closed form for the pair, and the 24
prisms and the table's cups build at 1.37e-12. A step that no longer shrinks
faster than by half is the sign of a double root that the Newton could read.

## Closed

PR 10829: a touch is read as a touch, so the cup shells from 60 mm to 60 m. The cup with one sharp corner and a rounded floor is `an-ellipse-that-touches-a-round-it-ends-on-is-read-as-a-crossing`.
