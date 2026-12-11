---
id: both-faces-reading-both-shared-walls-across-a-fold-are-signed-by-no-reading
kind: issue
title: a pair in which both faces read two shared walls across a fold, no vertex in reach, is signed by no reading today; which of two shapes reads it is a design question
status: open
opened: 2026-12-06
priority: P3
cost: M
design: true
refs: [two-shared-walls-converging-are-presented-on-one-and-never-parted, 8471]
---


## Finding

Re-homed from `two-shared-walls-converging-are-presented-on-one-and-never-parted`
at its close (2026-12-06), whose two witnesses no longer refuse.
No witness: nothing in the suite builds this pair today.

A pair in which **both** faces read **both** shared walls across a fold
(a plane against a sphere or cone across two arcs of one circle, no
vertex in reach) is signed by no reading in `injective`'s `departure`.
On the seam witness the plane's carrier signed the cylinder's one-wall
presentation only because each cylinder column is a ruling, along which
a plane's carrier is affine and so vanishes at most once in a column; on
a sphere or a cone that argument is gone.

The two-piece reading (`Presentation::Pair`, cut by a level between the
walls on `graph_beside`'s sheared axis, each wall the zero of one piece)
does not sign it: a separator that vanishes on both walls vanishes twice
in each column, so by Rolle its derivative along the column vanishes
between them, in one piece or on the cut, and `sign_on` reads a curved
zero by that derivative over the whole piece. Built and pinned on
`embedcorner/shared-walls` (`da1124d17`, `05ee27b00`; reverted at
`b5c5b68de`): on the floor's disc between two arcs of one circle
against the circle's cylinder, neither piece was signed.

## The design question

Two shapes would read it:

1. **Three pieces**: one per wall, each read by the separator's
   derivative near its wall, and the middle read by value. Needs a
   presentation of more than two pieces.
2. **One presentation between two curved zeros**, signed by the
   separator's second derivative along the columns being of one sign
   (strictly convex along each column and zero at both walls, so of
   one sign strictly between). Needs a margin argument the departure's
   lever does not have yet.

Open until a witness builds the pair; the choice goes to Ev then.
