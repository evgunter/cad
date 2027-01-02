---
id: a-rational-curves-bernstein-rows-are-written-three-times
kind: issue
title: A rational curve as Bernstein rows, span by span, is written three times
status: open
opened: 2026-12-27
priority: P3
cost: M
---

Found by the review of PR 10996 (S7).

A rational curve's weighted coordinates and weight over each knot span are formed
in three places:

- `skin::Spans` (`crates/sweep/src/skin.rs`), which `one_weight_of` multiplies;
- the rows inside `skin::apart`, in the same file;
- `weighted_row::Form` and `RowSpans`
  (`crates/geom-brep/src/pcurve_cache/weighted_row.rs`), for the arc rim's
  certificate.

`skin::apart` and `RowSpans::distance` are also one bound: the distance between
two rational curves at one parameter, by the largest quotient of the Bernstein
coefficients of their difference. The first reads two curves on one knot vector,
the second a row against an arc's own quadratic form cut to the row's spans, and
over a box it is read by number.

## What it would take

One home in `geom-core`'s spline module, beside `pieces::span_row`, that both
crates call: the rows by span, and the bound. `Spans` also drops a constant
weight and lowers a line's or a corner's degree, which stays with the skin.
