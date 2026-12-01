---
id: the-factored-reads-refused-bisector-window-has-no-reaching-row
kind: issue
title: The factored read's unlaned-carrier frontier has no row that reaches it
status: open
opened: 2026-12-01
priority: P3
cost: M
---


Filed by GERM U4c (PR 7818). One of `factored_crossing`'s typed
refusals has no row that a mutant reds.

## What

**An unlaned carrier** (`crates/topo/src/boolean/factored_crossing.rs`,
`plane_reads` returning `None` → `Err(frontier())`). Mutant M12 makes it
`return Ok(None)`, reading the pair as no factored pair at all, and it
survives. A carrier with no plane lane (a spline or a spiric) on one wall
of an equal cylinder pair with meeting axes is not built by any fixture
today; spline arms reach `cross` in U4d.

The refused bisector-plane window (mutant M10, which also read the pair
as no factored pair and so reached the curved lane's frontier,
`CurvedPierceUnsupported`) has its row since U4c's fix pass:
`crossing_equal_rods::a_rim_whose_bisector_window_is_refused_escalates_on_it`,
found by the review. U4c's first analysis, that no plain boolean reaches
that arm, was wrong.

## Fix

U4d's spline arms give M12 its row: a spline rim on a mitred wall.
