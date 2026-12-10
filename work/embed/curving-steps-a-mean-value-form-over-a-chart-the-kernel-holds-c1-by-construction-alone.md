---
id: curving-steps-a-mean-value-form-over-a-chart-the-kernel-holds-c1-by-construction-alone
kind: issue
title: curving's second-order form assumes a C¹ chart inside the cell, which no tier checks at rest
status: open
opened: 2026-12-09
priority: P3
cost: M
---

## Finding

Filed by lane `embedcone/apex-planes` (2026-12-09, PR 8840). A mean
value form over a cell, `f(m) + f′(ξ)·(x − m)` with `f′` enclosed over
the cell, holds only where `f` is C¹ inside the cell. A spline chart
with an interior knot of multiplicity at least its degree
(`KnotStructure::crease_runs`) has a first derivative that jumps there,
and a per-span hull of second derivatives does not hold the jump.

The kernel holds every face chart C¹ by its knot structure
(`docs/DESIGN.md`: a wall keeps its author's cuts "except where a face
or edge carrier is not C¹ by its knot structure"; fork 209's decision:
the skin cuts at its joints, `crates/sweep/src/skin.rs`
`crease_columns` and `crates/sweep/src/loft.rs` `sub_arc_walls`, and
import splits at its door, pinned by
`crates/step-import/tests/a_foreign_carrier_splits_at_each_c0_knot.rs`).
No tier checks it at rest: `crease_runs` is read in `topo` only by
`face_normal` and `injective`, and a face built through the
construction operators (`topo::construction`, `FaceSurface::New`) with a
creased spline is not refused for it.

PR 8840 guards `rates_on` with `c1_chart`: a creased spline chart, or
an approximated one, keeps the box reading. `curving`
(`crates/topo/src/injective.rs`, the second-order arm) rests on the
same premise and has no such guard.

## What is needed

Either a tier check at rest that refuses a face chart with an interior
crease run, which every mean value form in `injective` could then cite,
or `c1_chart`'s guard on `curving` too.
