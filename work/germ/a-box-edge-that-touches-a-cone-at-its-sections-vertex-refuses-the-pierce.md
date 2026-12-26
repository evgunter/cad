---
id: a-box-edge-that-touches-a-cone-at-its-sections-vertex-refuses-the-pierce
kind: issue
title: A box edge that touches a cone's wall at the vertex of its face's hyperbola refuses: a box whose top stands at the vertex's height builds no op
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Filed by `shell/open-conic` (2026-12-24).

A box face parallel to a cone's axis cuts the wall in a hyperbola, whose
vertex is the wall's highest point on that face. A box edge in the face
that passes the vertex level touches the cone there and crosses it
nowhere. Every op, both orders, refuses `CurvedPierceUnsupported` on that
edge, at ε 1e-6, 1e-9 and 1e-12:

- the cone of half-angle 45°, a metre high, its apex up; the box from
  0.3 m off the axis, its top at 0.7 m, reaching across the whole wall:
  its top edge touches the cone at the vertex;
- the same box with a side there too, so its corner is the vertex.

Near relatives build: the edge through the vertex along the axis, a top a
little above or below. The body wanted is an ordinary one, and the pose is
one that dimensions reach (a slot as deep as the wall there).

`a-line-tangent-to-a-cone-off-its-span-keeps-the-frontier` is the touch
outside the edge's span, and does not cover this. The user's way out is to
move the top off the vertex's height.
