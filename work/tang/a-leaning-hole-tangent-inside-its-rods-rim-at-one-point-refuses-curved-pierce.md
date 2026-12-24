---
id: a-leaning-hole-tangent-inside-its-rods-rim-at-one-point-refuses-curved-pierce
kind: issue
title: A leaning hole whose rim touches its rod's rim from inside at one point refuses CurvedPierceEscalated in every pose tried
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## The pose

A rod of radius 0.6 on `z ∈ [0, 1]`, its rim in `z = 0` tangent to the `y` axis
at the origin, less a rod of radius 0.3 tangent there from inside, which leans
away from the outer wall and runs past both caps. In `z = 0` the two rims touch
at the origin alone; above it the hole draws away from the wall. The result is
a valid body whose lower cap is a crescent pinched at one point.

The outer rod leans along `y` by 0 to 0.3 (and −0.25) per unit of height, the
hole across it by −0.05 to −0.2 and along `y` by −0.2 to 0.3. The outer rod is
two arcs, with a vertex at the touch or a quarter turn from it; the hole's one
vertex is at the touch.

## What it reads

All 26 poses (13 pairs of leans, both places of the outer vertices) refuse the
subtraction at the default `ε`, on main at `c0ebea16df`:
`CurvedPierceEscalated { operand: A, face: FaceKey(2v1), .., decision: ArcCylinderRoots }`,
where one pose read in full gives a margin of `2.4e-9`, between the band's zero
and its escalation.

The outer rod is cut to `z ∈ [0, 1]` first, and the hole's rod runs on below
it, so the hole's wall is tangent to the outer rim's arc at the touch: a double
root of the arc on the hole's cylinder. That this is the root that escalates is
read off the refusal's name and margin, not traced.

## Neighbours

- `tang/a-cylinder-through-a-hole-tangent-along-a-ruling-with-no-vertex-there-refuses-curved-pierce`
  (closed): the walls there are tangent along a whole ruling, here at a point.
- A hole cut by a plane tangent to its rim at a vertex (EMBEDGATE's landing
  census, shape C; its row is on `embedgate/landing-census`) is a built body
  that the at-rest gate refuses. Here nothing is built.

Two rods *outside* one another, tangent at one point of a plate and leaning
apart, do unite
(`crates/sweep/tests/two_curved_rims_tangent_at_a_vertex_alone.rs`).

Found by EMBEDGATE's lane on
`embedchart/a-face-whose-both-shared-run-the-carrier-signs-is-still-typed-stuck-by-unsigned-against`,
looking for a body whose walls cross past such a touch.
