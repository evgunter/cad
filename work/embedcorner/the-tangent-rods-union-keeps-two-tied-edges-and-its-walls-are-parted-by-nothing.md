---
id: the-tangent-rods-union-keeps-two-tied-edges-and-its-walls-are-parted-by-nothing
kind: issue
title: The tangent rods' union: two walls that share a node alone, two of their edges tied there, are parted by nothing
status: open
opened: 2026-12-24
priority: P1
cost: M
---

## Finding

`rims(t_a, t_b)` of `crates/sweep/tests/sheets_part_on_slanted_rims.rs`: a rod
of radius 1 about (1, 0) kept below `z = y·tan t_a`, and one of radius 2 about
the origin kept above `z = y·tan t_b`. The walls touch along `x = 2, y = 0`
and the rims cross at `(2, 0, 0)`. In `A ∪ B` a wall of each rod shares that
vertex alone. `A`'s lies below `B`'s cut plane and `B`'s above it, each with
an edge in the plane, and the two edges are tangent at the vertex. Tier 3
keeps them as a tie, and no side of the two walls, whose corners overlap in no
sector.

The embedding question refuses the pair `Uncertified`, `Departure` at the
vertex, at tilts (0, 0.3), (0.45, 0.5), (0.3, −0.4) and (0.5, 0.2). At
(0.45, 0.5) it refuses a plane against a cylinder at the same vertex too.
Measured 2026-12-24, each pair of faces asked alone, on PR 10175's branch and
on the gate with PR 10518, with PR 10402, and with PRs 10402 and 10376: the
same pairs are refused on all of them.

## Repair shape

The cut plane should part the walls: each lies on one side of it but for its
own edge in it, and tier 3 decided that the two edges part. So this may be a
gap in the arm that reads a tied vertex rather than a separator missing. Not
traced.
