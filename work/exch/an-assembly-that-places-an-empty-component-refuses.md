---
id: an-assembly-that-places-an-empty-component-refuses
kind: issue
title: step-import: an assembly that places a component with no geometry refuses the whole file
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused.

- `fusion-energy/cad_to_dagmc` @ `f4707ca4f087`, `tests/extrude_rectangle.stp` (Open CASCADE 7.5; MIT; sha256 `70f83d86afef`)
- `fusion-energy/cad_to_dagmc` @ `f4707ca4f087`, `tests/multi_volume_cylinders.stp` (Open CASCADE 7.5; MIT; sha256 `70ec76f53e7c`)

"An assembly placement no component's placement chain reaches — its
transform would govern no geometry" (`crates/step-import/src/entities.rs`).
The transform places a component whose representation holds no solid. It
governs nothing, so it can be skipped and reported. What must keep
refusing is a placement whose component does hold geometry and is not
reached.

## Read 2026-12-26 (nothing run)

The refusal is the last check of `resolve_instances`
(`crates/step-import/src/entities.rs`): any relationship whose `used` flag was never
set refuses. The check looks at the flag alone and not at whether the placed
representation holds a solid, so an empty component and a component that was
missed get the same words. The relationship keeps its `rep` (`Edge::rep`, the
representation placed), which is what a test for the difference would read.
