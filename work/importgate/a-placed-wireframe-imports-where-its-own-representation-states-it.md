---
id: a-placed-wireframe-imports-where-its-own-representation-states-it
kind: issue
title: step-import: a wireframe that an assembly places imports unmoved, its placement neither read nor reported
status: closed
opened: 2026-12-26
closed: 2026-12-26
pr: 11408
priority: P0
cost: E
branch: importgate/assembly-placements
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

## Resolution

The whole. A wireframe's curves are instanced by the walk that instances
solids, one copy for each path, and each is moved by `topo`'s `carrier_at`
with its span. `StepImport::Wireframe` is unchanged: `curves` holds the
copies one after another, and says nothing of which path made which. The
copies are bounded by `WIREFRAME_PLACEMENTS`.
