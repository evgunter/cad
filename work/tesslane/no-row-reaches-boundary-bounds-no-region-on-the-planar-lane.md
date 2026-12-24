---
id: no-row-reaches-boundary-bounds-no-region-on-the-planar-lane
kind: issue
title: No row reaches BoundaryBoundsNoRegion on the planar lane once a zero-area outer loop refuses at the frame
status: closed
opened: 2026-12-12
closed: 2026-12-24
priority: P3
cost: M
---


## What

Since PR 9073 (CHORD), `crates/mesh/src/planar.rs` `chart_frame` decides the outer loop's width under the run's band. A planar lamina's walk returns along itself, so its Newell sum cancels and it refuses `TessellateError::OuterLoopEnclosesNoArea` before `region::require_a_region` reads any parity (`crates/mesh/tests/faces_that_bound_no_region.rs` `a_planar_lamina_encloses_no_area_and_refuses`, which used to pin `BoundaryBoundsNoRegion` on the planar lane).

No row now drives the planar lane into `BoundaryBoundsNoRegion` (`crates/mesh/src/types.rs` `TessellateError::BoundaryBoundsNoRegion` still names "a planar or trimmed face"). The shape that should reach it is an outer loop of nonzero area whose triangulated sides are all of even count, such as a loop wound twice round one region. Either build that row, or, if no at-rest-reachable body has that shape, say so in the variant's doc.

## Closed (2026-12-24, tracker clean-up): merged into `mesher-refusals-whose-only-witnesses-the-gate-refuses`

That row already lists `BoundaryBoundsNoRegion` on the planar lane among the refusals that want a finished witness or retirement.
