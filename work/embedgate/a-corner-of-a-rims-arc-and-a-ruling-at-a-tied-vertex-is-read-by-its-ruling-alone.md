---
id: a-corner-of-a-rims-arc-and-a-ruling-at-a-tied-vertex-is-read-by-its-ruling-alone
kind: issue
title: A wall's corner of a rim's arc and a ruling is read by its ruling alone at a tied vertex, so two rims tangent there in arcs are refused
status: closed
opened: 2026-12-23
closed: 2026-12-28
priority: P1
cost: M
branch: embedgate/rim-corner-at-a-tie
---

## Finding

`sweep::all a_closed_conic_in_the_partners_face::ellipse_rims_tangent_outside_build_every_op`,
its "two arcs" pose, at the at-rest gate: `Uncertified { Vertex, Departure }`
on two pairs of walls in each of the two unions. A boss stands beside a hole,
both leaning, their elliptic rims tangent at one vertex in one plane, a vertex
of each rim there. The body is valid: the two cylinders touch along one ruling,
one wall is above the rims' plane and the other below, and the rims bend apart
at 12.17 per metre. Tier 3 keeps the rims' tie.

Each wall is a corner there of its rim's arc and a ruling. The corner is
presented by the ruling, so its other side is straight in the chart. That side
is not the rim and is not on the plane the tied-vertex arm reads, which finds
no tied side in a cell of any size. With each rim one segment the wall is read
by the rim itself, and the arm parts it
(`embedcorner/two-walls-each-read-past-a-tied-vertex-are-refused-before-the-tie-is-asked`).

This is cause 7 of
`fourteen-bodies-refused-where-two-faces-meet-at-one-vertex` on
`embedgate/tangent-at-a-vertex`, for a curved wall.

## Fix

The tied-vertex arm reads such a corner from its tied arc, run on past the
vertex along its conic, where the ruling leaves onto the arc's face side
(`injective::tied_rim`). No other separator is handed that reading.

## What it does not reach

- A corner of two curves, or one that runs round its ruling.
- The crossing rims (`sheets_part_on_slanted_rims`), but at three of the row's
  nine tilts, (0, 0.3), (0, 1) and (0, −0.5), where the lower rod is cut flat:
  its rim is then straight in the wall's chart, and `A ∪ B` is embedded. At the
  others the wall's corner is of
  two curves. `B ∖ A` is refused at all nine, since PR 11495 by its arm
  (`injective::into_corner_apart`). A verdict names one pair, and the
  walls are not the only one: traced on main `534aedfdb4` at 1e-9, `A ∪ B` at
  (0.45, 0.5) and `B ∖ A` at (0.2, 0.5) and (0.45, 0.5) are refused at a flat cap
  against a wall, where tier 3 keeps no tie between the two faces. No reading of
  the tied arc reaches those.
- `A ∪ B` with the lower rod cut flat at other tilts of the upper cut. At
  (0, 0.004), (0, 0.05) and (0, 1.3) it is refused at the flat cap 1v5 against
  the outer wall 8v7, with this reading or without (the reviews of PR 12038).
  It is the blocker of (0.45, 0.5) and (0.5, 0.45) too, where the cap and the
  wall are 0.05 rad apart and a corner's quadrant leans 1/16 past its edges. The
  reflex-corner lane's `embedgate/leaner-corner` reads those two with a quadrant
  that leans less. It has not been asked at the three tilts here.
- The same corner on a plane is read too, but the kiss, which lists this cause,
  has others as well and is not tried yet.
