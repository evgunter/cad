---
id: the-factored-reads-refused-bisector-window-has-no-reaching-row
kind: issue
title: The factored read's refused bisector-plane window, and its unlaned-carrier frontier, have no row that reaches them
status: open
opened: 2026-12-01
priority: P3
cost: M
---


Filed by GERM U4c (PR 7818). Two of `factored_crossing`'s typed
refusals have no row that a mutant handing them back to the quadric
door reds. C5 forbids that hand-back; the code refuses typed, and only
these rows are missing.

## What

- **A refused bisector-plane window**
  (`crates/topo/src/boolean/factored_crossing.rs:382`, `plane_reads`'
  `Err(refusal) => match refused(refusal.leading().why)`). Mutant M10
  makes its `Some(e) => return Err(e)` arm `return Ok(None)`. It
  survives.
  - The read decides the span's ends first, as main does, and a pose
    `Lies` puts every point within ζ. So a window reaches this arm only
    when the span's ends read on the plane while its middle stands in
    the band's gap off it.
  - U4c built two fixtures for that, with A's rim's ends on the plane
    `z = x` and its middle 3ζ off. Both raise a different
    near-coincidence before the factored read is asked:
    - A's cutting plane turned 3ζ about the rim's chord: the mitre itself
      refuses, `Coincidence(SectorSide)` on `enters_material` at 6ζ.
    - B turned 6ζ about the same chord: the union escalates
      `Containment(Loop(Boundary))` on `curve_carrier_gap` at 1.84ζ.
- **An unlaned carrier** (`factored_crossing.rs:163`, `plane_reads`
  returning `None` → `Err(frontier())`). Mutant M12 makes it
  `return Ok(None)`. It survives. A carrier with no plane lane (a spline
  or a spiric) on one wall of an equal cylinder pair with meeting axes
  is not built by any fixture today. Spline arms reach `cross` in U4d.

## Fix

- A topo-internal row that calls `factored_crossing` directly on a
  synthetic `cross` refusal for the bisector plane, as `planar_lane_rows`
  does for `span_verdict`, would reach M10's arm without a boolean.
- U4d's spline arms give M12 its row: a spline rim on a mitred wall.
