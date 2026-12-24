---
id: a-newton-toward-a-touch-reads-a-crossing-at-a-tight-tolerance
kind: issue
title: A cup 600 mm long with leaning rounded corners often cannot be shelled, and one 2 m long never, because a touch of two moved faces is read as a crossing short of the corner
status: review
opened: 2026-12-24
priority: P1
cost: M
refs: [a-box-with-rounded-bottom-edges-cannot-be-shelled-open]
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

## Done when

A carrier that touches a surface is read as touching it at every tolerance
the kernel takes, and the 24 build at 1e-12. A step that no longer shrinks
faster than by half is the sign of a double root that the Newton could read.
