---
id: a-boxed-caps-edge-is-not-read-by-its-held-numbers-where-the-cell-runs-past-its-end
kind: issue
title: A bend over a box refuses at its cap: tier 3 holds the cap's edge on both faces, but a cell beside the edge's end is not read by what it holds
status: open
opened: 2026-12-28
priority: P1
cost: M
---

## Finding

A bend of major radius 2 and tube radius 0.5 (`sweep::tube_along_arc`, one
radian), one radius boxed by ± 1e-6 at `Sym<Interval>`, ε 1e-9, asked the
embedding question on main `405b44efc9d` with `injective`'s `Rests`. It refuses
`Uncertified { shared: Edge, arm: Departure }` between a flat cap and the half of
the torus wall beside it, on the edge they share. By ± 1e-9 it is embedded.

**Both numbers are there.** In every cell that asks for them tier 3 holds the
cap's edge on the cap's plane, proved zero. The wall's image of it is proved zero
over the boxed tube radius, and stands at most 9.2e-12 from it over the boxed
major radius. The sum is far within ε.

**They are not asked in most cells.** Where the side's value did not decide, the
side did not lie on its edge (`Along::on_edges` false) in 545 asks of 717 over the
tube radius, and in 531 of 698 over the major. `Rests::off` answers nothing there,
since the edge's numbers are of its span. The rest were on the edge, where the sum
is read.

**Which images are not proved zero.** Two on the wall, each decided within the
band: over the tube radius, the circle that runs along the bend on each half of
the wall; over the major radius, these and the caps' circles. The term is the
same in all of them, the circle's radius against the chart's (`EnvelopeTerm::Radius`).
Neither is what stops the bend.

## Reading, not traced

A cap's circle is two half circles, one on each half of the wall, ending at the
two seams. A cell beside such an end is bounded there by the seam's line, whose
place carries the box's or the frame's width, so the rectangle runs a little past
the edge's end at every member, at every size of cell. The pins do not meet it:
their rims are closed.

At each member the face in the cell ends at the seam, so a point of it is still
opposite a point of the edge. So the numbers may hold for the face's points there
too, though not for the whole rectangle's side.

## Fix

Trace one such cell first: what `line_ranges` leaves uncovered, and how wide.
Then either cover the side to the seam's line at each member, or let `Rests` ask
only that the face's part of the side is covered. With a row that must refuse: a
side past its edge's end where the face goes on.

## 2027-01-02: two more bodies, both common

On main 6290b964f24, ε 1e-9, at most 4,000 pairs. Each refuses `Uncertified`,
`Departure`, between a flat face and a round wall on a half circle that they share.
No member does.

| | a member, splits | ±1e-9 | past it |
|---|---|---|---|
| **a rod turned and then cut**: radius 0.5, height `0.9 + s`, less a square prism through its top, both turned by 1.1 rad about (1, 2, 3) | 7 | embedded, 7 | ±1e-8 to ±1e-5: refused after 1,030 to 2,434 |
| the same, cut and not turned | 5 | embedded, 5 | embedded, 5 |
| **a block with a cross hole**: 2 by `1 + s` by 2, a rod of radius 0.5 drilled along `y` after an exact quarter turn about `x` | 4 | embedded, 5 | ±2e-8 to ±1e-4: refused after 677 to 1,104 |
| a block whose hole is along its own extrusion, its height moving | 5 | embedded, 5 | embedded, 5 |

Turned by the number π/2 in place of the exact quarter, the block answers alike.
The shells of a block with two round notches and of a groove beside a cross hole
passed 7.5 and 9.7 GB in their cavity gate over a box (before `Rests`), at just
such half circles: 13,033 of 13,395 splits read and 5,864 of 6,388.

**What does not cure them.** A third source for the zero was tried: the wall's
image proved on the cap's plane as an identity. It holds for all of the rod's and
the block's half circles, and it moves no count, as a side is asked only where it
lies on its edge (`Along::on_edges`). On the rod 2,297 pieces list the edge with
that flag false. The last of them are 3.75e-7 by 2.15e-7, the size of the box.
(Traced on PR 11992, before `Rests`.)

**A way, not tried.** A cap's rim here is two half circles on one circle. Past the
vertex that ends one of them the side is on the other, which is held on the same
plane: where both are, the whole side is, whichever holds which part of it.
