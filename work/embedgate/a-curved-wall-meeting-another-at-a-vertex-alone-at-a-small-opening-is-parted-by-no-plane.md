---
id: a-curved-wall-meeting-another-at-a-vertex-alone-at-a-small-opening-is-parted-by-no-plane
kind: issue
title: A curved wall meeting another face at a vertex alone at a small opening is parted by no plane: wedges_apart's normal comes short near √ε, and the carriers' bisector is offered for planes alone
status: open
opened: 2026-12-21
priority: P2
cost: M
---


## Finding

At a vertex two faces share alone, where both parts are presented as
corners there (`Zero::Point`), `injective::planes_through` offers
`wedges_apart`'s plane, the nearest point of the corners' axes' hull at
`f64` (`gordan`). Its own doc says that near a least cosine of `√ε` (about
`1e-7`) the normal can be missed or come a few `1e-8` short. Main's
slotted pyramid meets that: its two slot walls open at about `2e-7` rad,
and the plane `gordan` returns parts the axes at `f64` but leaves one wall
undecided at the band, so the walk splits to the depth floor
(`work/embedgate/the-gates-whole-body-ask-cannot-certify-the-slotted-pyramid-at-the-default-eps.md`).

For two plane faces the fix offers a second plane, the bisector of the two
carriers' stored frames (`injective::carriers_bisector`), which keeps every
digit however thin the wedge. A curved face has no one normal, so it is not
offered there: a curved wall meeting another face at a vertex alone at the
same small opening would be read by `wedges_apart`'s plane alone, and would
fail the same way.

## Fix

The analogue for a curved face is the bisector of the two tangent planes
at the vertex, with the departure read past first order where a face
curves away from its tangent plane toward the other. No fixture measures
it yet: a first row would be a cylinder wall and a plane meeting at a
vertex alone at an opening of about twenty bands.
