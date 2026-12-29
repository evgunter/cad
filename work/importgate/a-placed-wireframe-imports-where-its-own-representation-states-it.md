---
id: a-placed-wireframe-imports-where-its-own-representation-states-it
kind: issue
title: step-import: a wireframe that an assembly places imports unmoved, its placement neither read nor reported
status: open
opened: 2026-12-26
priority: P1
cost: E
---


## What

`resolve` (`crates/step-import/src/entities.rs`) reads the assembly's
placements for a file of solids only: the `Shape::Wireframe` arm makes an
empty instance list, so `resolve_instances` never runs. A
`GEOMETRICALLY_BOUNDED_WIREFRAME_SHAPE_REPRESENTATION` that a
relationship places comes back at its own coordinates, and nothing says
that a placement was passed over.

Run on 2026-12-26: `tests/fixtures/curveset_rational_circle.step` with a
holder added and its wireframe placed 5 mm along x. The circle comes back
centred at the origin, as from the file unplaced, and the ledger is the
same.

## What would close it

The least: refuse typed where a file of a wireframe relates it with a
transform that is not the identity at the file's band, naming the
relationship. The whole: move the curves by the composed motion, and one
copy for each path. Each placement is to be read in its own
representation's unit, which `Resolver::item_defined_transformation` does.
