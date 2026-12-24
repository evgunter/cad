---
id: lens-runs-takes-a-raw-span-whose-cover-is-argued-only-in-the-census
kind: issue
title: lens_runs takes a raw (f64, f64) span whose certification is argued only in the endpoint census's prose
status: open
opened: 2026-12-09
priority: P3
cost: E
---


## Finding

Found by the review of PR 8827 (`review/census-injective-341.md`, S2,
on `embedcorner/review-census-injective-341`, `531696ab21`). Cited at
main `02a71cadfb`.

- PR 8827 argued 8188's six endpoint reads safe under the endpoint
  census's class (2): a span that `boundary_of` certifies through
  `certified_lift`
  (`crates/geom-core/tests/certified_endpoint_census.rs:866-869`).
- That argument lives only in the census prose. `lens_runs` takes a raw
  `span: (f64, f64)` (`crates/topo/src/injective.rs:12695`). Its unit
  rows already pass a hand-made `(0.0, TURN)` (`:51877`, `:52179`).
- A future production caller that hands it a span not from `boundary_of`
  would get the class's cover silently. The census would not move,
  because the read count is unchanged.

## Fix

Carry the certification in the type: a span type that only
`boundary_of` (and a test constructor) can make, taken by `lens_runs`,
`lens_leaves` and `lens_graph`. Or state the precondition at each site,
in the form class (2)'s other members (`graph_pieces`) use.

**2026-12-22**: the census is deleted, so the argument is written nowhere. The span is two `f64`s still; `geom_core::Ends`, which only a value that certifies yields, is the type that would carry it.
