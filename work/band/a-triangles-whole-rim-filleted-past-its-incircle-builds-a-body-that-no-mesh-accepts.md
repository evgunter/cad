---
id: a-triangles-whole-rim-filleted-past-its-incircle-builds-a-body-that-no-mesh-accepts
kind: issue
title: The whole top rim of a triangular prism filleted past the triangle's incircle builds a body that validate accepts and the mesh refuses
status: open
priority: P0
cost: M
opened: 2026-12-25
---

## What a user meets

A triangular prism, every edge of its top asked for, filleted at a radius
larger than the triangle's inscribed circle. No such rounding exists: the
ball that rests on two walls has passed the third. It **builds**, and
`validate_geometric` accepts the body. `mesh::tessellate` then refuses it
with `Triangulation` at one face, so the part looks finished until it is
drawn or exported.

P0: a live wrong answer, on straight edges alone.

## Measured on main `da1eed6f35`, ε 1e-9

A right triangle with legs of 1 and a height of 1.5, whose incircle has the
radius 0.2929:

| Fillet radius | |
|---|---|
| 0.29 | sound |
| 0.3, 0.32, 0.4 | builds; `validate_geometric` accepts; the mesh refuses |

On PR 11084's head, which changes nothing here, the 3-4-5 and the equilateral
triangle do the same from 1.001 to 1.3 times their incircle's radius. The
chamfer refuses there ("a face's boundary crosses itself"). Squares,
rectangles and a trapezoid refuse the fillet, `FaceClearance`.

Found by the review of PR 11084. Not checked on main after `da1eed6f35`.

## Two faults

1. The blend's screens read each edge and each corner alone, and none reads
   that the three trims have passed each other on the shared face.
   This is by inference from the table, not traced.
2. `validate_geometric` accepts a body with a face that bounds no region.
   Whichever the first cure is, say why the validator is silent, and file
   that separately if it is wider than this.

## Done when

Each triangle refuses, typed and naming the largest radius, from its
incircle's radius up, for the fillet as for the chamfer, and builds a body
that meshes below it.
