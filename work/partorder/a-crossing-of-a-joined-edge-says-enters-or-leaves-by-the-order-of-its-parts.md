---
id: a-crossing-of-a-joined-edge-says-enters-or-leaves-by-the-order-of-its-parts
kind: issue
title: Where a face crosses an edge that a union joined from two of its parts, the vertex is named Enters in one order of the parts and Leaves in the other
status: dispatched
opened: 2026-12-28
priority: P1
cost: M
branch: partorder/vertices-of-the-finished-body
---

## What a user meets

Two prisms side by side are united, and the union is met with a slab whose two ends cross
them. The vertices where the ends cross the edge that the two parts share a corner line on
take other names when the parts are listed the other way round, though every cell stands where
it stood. So a reference to one is lost by reordering a union.

The least one drawn: the slab is x in [-3, 3], y in [-1.5, 0], z in [-3, 3]. The parts run
over z in [-1, 4], on the triangles (0, 0), (-0.5, 0), (0.5, -0.5) and (0, 0), (0, -0.5),
(0.5, -0.5). At (0.5, -0.5, 3) the vertex of `slab ∩ union` is `Crossing { .., Enters, .. }`
in one order and `Leaves` in the other.

**How often.** Found by the review of PR 11965, which drew 1,437 documents of two to four
wedges about a line or a point, in every order of the parts: 36 differ so. Main has it as
well (`4a85bbddd08`, on the four documents tried).

## Why

Read and not traced. N2 reads one edge as its body stores it
(`crates/editor-core/src/names/README.md`, Vertices: "a direction is read, never chosen"). An
edge that a union joined of two parts' edges is stored the way that one of the two ran, and
which one is kept follows the order. Its name is the `Merged` set of the two, which says no
direction, so `Enters` against it says nothing that holds still. A union's own vertex on such
a line is `Through { entering }`, which says which of the set's edges run inward.

## Done when

The two orders give one name, there and over drawn unions in every order of their parts.

## Beside it, not traced

The same review found one vertex whose name leaves out a corner. The slab is x in [-3, 0],
y in [-1.5, 0], z in [-3, 3]. The parts are (0, 0), (0, -0.5), (0.5, 0.5) and (0, 0),
(-0.5, 0.5), (-0.5, 0) over z in [-1, 0], (0, 0), (-0.5, 0), (0.5, -0.5) over [0, 4], and
(0, 0), (-0.5, -0.5), (0.5, -0.5) over [1, 4]. Their union holds two vertices at (0, 0, 0),
and the slab joined with it one, which is named for one of the two though an edge of the
other ends there. Main names it alike.
