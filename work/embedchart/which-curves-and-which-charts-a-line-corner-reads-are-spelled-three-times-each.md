---
id: which-curves-and-which-charts-a-line-corner-reads-are-spelled-three-times-each
kind: issue
title: Which curves a line corner reads is spelled three ways in injective.rs, and which charts read a corner at a vertex alone is listed three times
status: open
opened: 2026-12-24
priority: P3
cost: E
---

## Finding

Found in the review of `embedgate/cone-corner-alone` (PR 10243). All in
`crates/topo/src/injective.rs`.

**Which curve a line corner reads** has three spellings, each built on the one
before it: `ChartCurve::is_enclosed_only` (the rows with no closed form),
`ChartCurve::enclosed_on` (those, and a section's focal image on its cone) and
`beside_a_line` (those, and a harmonic curve off a torus). Each has its own
callers, and a new kind of row has to be weighed at all three. `reading_in`
asks `is_enclosed_only` of a spline face beside them.

**Which chart reads a corner at a vertex alone** has three lists:
`quadrant_chart` (two curves: a plane, a cylinder), `line_quadrant_chart` (a
line and a curve: those, a cone and a torus) and `alone_run`'s own match (a
plane, a cylinder), which is `quadrant_chart` without the whole-face test.

## What is owed

One place that says what each chart reads, by the kinds of its two edges, with
the argument for each entry beside it; or the reason the lists have to differ
written at one of them, with the others pointing to it.

## Read 2026-12-26 (nothing run)

Still so on current main, with two changes to the lists above.
- `line_quadrant_chart` now admits a spline chart as well as a cone and a
  torus. Its doc carries the argument for each of the three, and points to
  `curves_corner` for why two curves are read on `quadrant_chart` alone. So the
  half "the argument for each entry" is there for this list.
- `alone_run` still spells `matches!(s, Plane | Cylinder)` itself (`charted`).
- There is a further list by chart and curve kind: the `reflex` match in
  `reading_in`, which goes chart by chart over straight, harmonic, focal,
  `Projected` and wall rows, and calls `is_enclosed_only` only in its spline
  arm. A single table would have to cover it too.
