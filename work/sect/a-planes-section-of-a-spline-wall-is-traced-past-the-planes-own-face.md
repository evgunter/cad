---
id: a-planes-section-of-a-spline-wall-is-traced-past-the-planes-own-face
kind: issue
title: A plane's section of a spline wall is traced and proved over the whole wall, however little of it the plane's face reaches
status: parked
opened: 2026-12-25
priority: P2
cost: H
design: true
blocked_on: [a-fitted-section-holds-a-span-for-every-step-of-its-march, an-edge-a-plane-cuts-on-a-spline-wall-is-proved-again-past-its-searchs-pivot]
---

Found by LATHE (2026-12-25) with
`an-edge-a-plane-cuts-on-a-spline-wall-is-proved-again-past-its-searchs-pivot`.
A design question, for SECT.

## What

A plane face's section with a spline wall is read whole
(`ImplicitSection::all`, `crates/geom-brep/src/ssi/implicit_chart.rs`): each
branch over the wall's whole rectangle, though the plane's face reaches a
part of it. An edge then stores the component's whole curve and its own
span, and one proof serves the component (O5,
`crates/geom-brep/README.md`). So what an edge pays for its proof, its image
and its bounds follows the wall's length and not its own.

## Measured

A loft of three circles with a box taken out across its rim. The notch is
some 18 degrees wide.

- **Main** (`42e2330842`): a wall is a quarter turn, and the floor plane's
  curve on it has 349 control points. `Ends::branches` takes 2.7 × 10⁹
  instructions.
- **`lathe/loft-exact-wall`** (8c4a8d0977): the wall is the whole circle, and
  the curve goes once round it, with 1391 control points. The planes of the
  notch's two sides also cross the wall's far side, where no edge comes of
  it. `Ends::branches` takes 11.0, and `ImplicitSection::all` 16.8 against
  3.3.

## The question

Whether a section is traced only where the partner's face can reach, and if
so what then is the component that a proof serves. For: the cost follows
the cut, on main's walls too. Against: the search proves its list complete
over the wall, which readers rely on, and two operations with one wall would
no longer share one section. A trace bounded by the face's certified box,
complete within it and saying so, is one shape. Its ends would be cuts, as
the ℝ³ lane's are at its slab (`BranchEnd::Cut`), which a chart lane has none
of today.

The proofs made again are the larger cost and come first.

## Waits (SECT, 2026-12-25)

For the two rows that it names, and then for a new measurement. What an edge
pays follows the wall's length through the size of the curve and through the
proofs made again, and those two rows take on one each. What is left after
them decides whether the question is worth a design. Bounding the trace gives
up a list that is complete over the wall, and one section shared by every
operation on it, so it needs a cost that nothing smaller takes away.
