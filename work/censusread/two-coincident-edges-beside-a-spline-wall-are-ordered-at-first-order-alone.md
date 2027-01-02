---
id: two-coincident-edges-beside-a-spline-wall-are-ordered-at-first-order-alone
kind: issue
title: Two coincident edges whose walls touch along the line are not ordered where a wall is a spline face, so each wall's own edge passes there even where the thin wedges are material
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`census::sheet_beside` orders two sheets that leave a line along one ray by how
their surfaces bend apart (`geom_brep::tangent_jet`), and reads nothing
beside a spline face (`RayPair::Unread`): the jet reads an implicit form,
which a spline face has none of. What follows depends on the edge:

- a cusp or a slit with a spline wall refuses, `TouchUnread::Degenerate`;
- a spline wall's own edge beside another wall's, on a line the two touch
  along, falls back to the first order (`census::strictly_inside`), where
  the two half planes read disjoint. That is right where the thin wedges
  are void, and **passes a wrong form where they are material**, as every
  wall did before the bend was read.

Found by reading the code; no body measured. Owed: the second-order side
off the spline's own chart (the edge's `charts` hold where the point lies on
it), or a refusal where the order is not read.
