---
id: a-representation-of-a-kind-the-importer-does-not-read-is-passed-over-beside-solids
kind: issue
title: step-import: a surface, a tessellated shape or a mapped copy of a part, stated beside a file's solids, is left out unsaid
status: open
opened: 2026-12-26
priority: P0
cost: M
---

## What

`resolve_shape` (`crates/step-import/src/entities.rs`) reads three
representation keywords, and only where the record is a simple instance. Its
last arm passes over every other representation. With no solid in the file
the import refuses (`NothingToImport`); beside a solid it says nothing.

Run on 2026-12-26, each beside the cube of
`freecad/twobody_importexport.step`. Each imports as the cube alone, with
nothing on the ledger:

- a `MANIFOLD_SURFACE_SHAPE_REPRESENTATION` of a `SHELL_BASED_SURFACE_MODEL`;
- a `TESSELLATED_SHAPE_REPRESENTATION` of a `TESSELLATED_SOLID`;
- `( REPRESENTATION(…) SHAPE_REPRESENTATION() )` holding a `MAPPED_ITEM` of
  the cube's own representation: a second copy of the part, which is left
  out. The same item in a simple `SHAPE_REPRESENTATION` refuses.

One that a transform places does refuse, since its placement reaches no
content.

Two committed files are read past in this way:

- `wild/nist/nist_ftc_09_asme1_rd.stp`: `#5786`, a
  `GEOMETRICALLY_BOUNDED_SURFACE_SHAPE_REPRESENTATION` of a `GEOMETRIC_SET`;
- `wild/zoo/helix_defaults_negative_extrude_output.step`: `#84`, a complex
  `DRAUGHTING_MODEL` and `SHAPE_REPRESENTATION` that holds a `MAPPED_ITEM`.

`work/exch/a-shape-aspects-own-representation-refuses-the-solids.md` records
the silence for annotation, and its report of what was passed over would
reach these too. This row is the part of it that loses shape.

## What would close it

Decide by the item, as that row recommends: a surface, a shell, a
tessellated solid or a mapped copy of a part that is not read refuses, and
annotation is passed over and reported. A refusal by keyword alone would
refuse both files above, which import today, so what their items are has to
be read first.
