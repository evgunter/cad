---
id: a-spline-chart-short-and-far-from-zero-fails-pcurve-certification
kind: issue
title: A spline chart short and far from zero fails pcurve certification on its straddle or foot
status: open
opened: 2026-12-21
priority: P3
cost: M
refs: [9698]
---

Filed by BOXFINISH's `boxfinish/collapsed-side-lever` (PR 9698), from
both of its last confirming reviews, which met it building fixtures. It
is a class finding about the certifier, not about that PR's reading.

## What

Two fixture refusals at `crates/geom-brep/src/pcurve_cache/spline_incidence.rs`'s
names:

- **`pcurve_spline_chart_straddle` (`STRADDLE`).**
  `test_support_fixtures::cube_topped_by` fails `Certify` here on a top
  whose knot domain is short along a channel and far from zero, for
  example `[1e6, 1e6 + 1e-3]` or `[3.3e7, 3.3e7 + 0.01]`. One review saw
  it on 88 of 228 shaped domain pairs, the other on 15 of 64.
- **`pcurve_spline_chart_foot` (`FOOT`).** The `Interval` copy of a
  seamless spline tube (RESTFRONT's
  `crates/topo/tests/a_seamless_spline_tube_reads_its_sense.rs`) is
  refused here when its chart's domain is moved off `[0, 1]`.

## Legitimate, or a loss of reach

**The straddle cases read as legitimate.** On `[1e6, 1e6 + 1e-3]` the
unit dome's chart runs 1000 m per chart unit, and a knot's ulp at 1e6 is
about 1.2e-10, so one ulp of a parameter is about 1.2e-7 m. On
`[3.3e7, 3.3e7 + 0.01]` it is about 3.7e-9 × 100 = 3.7e-7 m. Both are
far over the witness band (1e-9). The chart cannot place a point
to within ε, and a straddle the certifier cannot decide is the honest
answer. Not confirmed against the certifier's own margin.

**The foot case is not settled.** The tube's domain moved off `[0, 1]`
by a few units keeps its parameter ulps far under ε, so on the numbers
above it should certify. It may be a loss of reach.

## What would close it

Read the `FOOT` refusal on the moved tube at `Interval`: its margin and
band, and whether the enclosure's width is the knots' own or the
certifier's. If the straddle cases are wanted as fixtures, they need
a coarser ε or a chart re-based near zero, not a certifier change.
