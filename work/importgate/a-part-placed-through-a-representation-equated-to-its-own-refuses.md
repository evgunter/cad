---
id: a-part-placed-through-a-representation-equated-to-its-own-refuses
kind: issue
title: step-import: an assembly that places a part's plain representation, and ties that to the one holding the solid with no transform, refuses
status: open
opened: 2026-12-26
priority: P2
cost: M
---

## What

A `SHAPE_REPRESENTATION_RELATIONSHIP` with no transform says that two
representations are of one shape, in one frame. A part can have a plain
`SHAPE_REPRESENTATION` of placements, tied in this way to the
`ADVANCED_BREP_SHAPE_REPRESENTATION` that holds its solid, and an assembly
that places the plain one.

`resolve_instances` (`crates/step-import/src/entities.rs`) skips a
relationship with no transform. So the solid's representation reads as one
that no placement covers, and the file refuses. Run on 2026-12-26 on a cube
placed so: "a shape representation the assembly's placements do not cover".

Twenty-four committed files tie a part's two representations in this way, all
of them files of one part. No committed assembly does. NIST's
`vaccase_asm_solid.stp` stops on this same refusal
(`work/exch/three-assemblies-refuse-past-their-uncertainties.md`); whether
this is why was not checked, as the file is not committed.

A wireframe tied so refuses too, since a file's wireframe is placed by the same
walk. Before PR 11408 it came back unmoved, with nothing said.

## What would close it

Read such a relationship as the identity between its two representations, in
the direction that leads from the content to what is placed. The two may
state different units, and nothing says which of the two is the holder, so a
file that ties them in a ring has to be bounded and refused as a cycle of
placements is.
