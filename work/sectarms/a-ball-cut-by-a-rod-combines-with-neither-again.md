---
id: a-ball-cut-by-a-rod-combines-with-neither-again
kind: issue
title: A ball cut by an off-axis rod refuses every boolean with that ball or that rod: the result's fitted edge lies on the surface it is read against
status: closed
opened: 2026-12-24
closed: 2026-12-29
priority: P0
cost: M
---

Filed by the `sectarms/germs-order-along-a-spline-edge` lane, which was
looking for a body whose join runs along a spline edge.

## What

A is a ball of radius 1 at the origin. B is a rod of radius 0.4 along
`z`, its axis at `x = 0.3`, from `z = -2` to `2`. All four of A ∖ B, B ∖ A,
A ∩ B and A ∪ B build. **Each then refuses every boolean tried with A, with
B or with another of the four**, though each is an ordinary body and an
operand of its own: `(A ∩ B) ∪ (A ∖ B)` is the ball.

| Operands tried | Refusal |
| --- | --- |
| A with B ∖ A or A ∩ B | `SplineCrossingUnsettled { why: Tangency }` |
| A with A ∖ B or A ∪ B | `SplineCrossingUnsettled { why: Meter { row: "geom_brep::CompositeRead::Posed" } }` |
| B with A ∖ B, B ∖ A or A ∪ B | `Tangency` |
| B with A ∩ B | `Meter` |
| two of the four | one or the other |

The same rod from `z = 0` to `2`, which leaves the ball at one end only,
refuses alike. Tried in release at the default ε (1e-9) on main at
`420743348`, by `topo::{union, subtract, intersect}` in both operand
orders. Each set was stopped at 60 s: 31 of the long rod's booleans and 42
of the half rod's had answered, all of them with these refusals. ε 1e-6
and 1e-12 are not tried.

## Why

Read from the refusal and the code, not followed in a run. The section of
the ball and the rod is a fitted spline edge, which the result keeps. It
lies on the ball and on the rod, so against either one the ring composite
(`geom_brep::curve_face::composite`) is zero within the band along the
whole edge. That is a covered edge and not a crossing, and the arm
answers it as a tangency, or before that as a meter it cannot pose. An
edge on a circle or a line has readings that say it lies in the face.

`a-loft-cut-in-two-does-not-unite-again` refuses in the same place, but
waits on whether two spline surfaces may be read as one. Here both
surfaces are analytic, and that question does not come up.

## Done when

The table's pairs build at 1e-6, 1e-9 and 1e-12, or have a row of their
own that says what stops them. `(A ∩ B) ∪ (A ∖ B)` has the ball's volume
and `(B ∖ A) ∪ (A ∩ B)` the rod's.

- 2026-12-24 — dispatched: SECTARMS builds it, PR 10706 (an edge of a glued face lies on its partner by the glue's record). What that PR leaves refusing stays on this row. (SPLICE orchestrator)

## Where it stands (SECTARMS, 2026-12-24)

An edge that bounds a glued face is now read on its partner's surface by
the glue's record, at the crossing search, at a corner that the two solids
share and at one that pierces a face (`crates/topo/README.md`, C4). So
`(A ∖ B) ∖ B` answers `A ∖ B` at 1e-6 and 1e-9, for the ball, a cone's
frustum and a torus (`crates/sweep/tests/a_cut_body_answers_its_own_tool_again.rs`).

What is left:

- the ball at the least ε and a cylinder at every ε stop at a corner's dividing
  ray
  (`work/splice/a-corners-divider-along-the-partners-edge-in-band-refuses-the-corner.md`);
- the table's other pairs, which stop where a join runs along the fitted
  edge, or is read against it.

- 2026-12-28 — main at 0a429e6f53, both operand orders, at 1e-6 and 1e-9
  alike. Of 70 operations over the 14 pairs, 34 answer, each with a right
  volume, and `(A ∩ B) ∪ (A ∖ B)` is the ball. 36 refuse: 20
  `EdgeCarrierUnsupported` at the site `GermFrame`, 15
  `CurvedPierceUnsupported`, among them `(B ∖ A) ∪ (A ∩ B)`, which should be
  the rod, and 1 `SpheresMeet`.
- 2026-12-29 — closed. 69 of the 70 answer at 1e-6, 1e-9 and 1.37e-12, with
  right volumes, in `crates/sweep/tests/a_body_cut_by_a_rod_combines_again.rs`.
  A germ along a fitted edge rides the pair's carried section, and two edges cut
  by one pair of surfaces are placed on that section by the glue's record
  (`crates/topo/src/boolean/one_section.rs`). The other is
  `two-shells-that-touch-along-an-edge-of-one-carrier-refuse-as-spheres-that-meet`.
  With the ball's poles off the rod's axis, or a cylinder, a cone or a torus for
  the ball, 277 of 336 answer at 1e-9, 151 before. What refuses is on
  `a-rod-and-what-it-was-cut-from-refuse-to-unite-in-the-join`,
  `two-parts-of-one-section-that-share-no-pair-of-ends-refuse`,
  `a-split-spline-seam-on-one-wall-never-joins-or-finishes` (pcert) and
  `two-copies-of-one-cut-edge-are-measured-as-sector-bounds` (splice).
