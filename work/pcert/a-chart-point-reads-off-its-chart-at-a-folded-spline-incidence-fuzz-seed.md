---
id: a-chart-point-reads-off-its-chart-at-a-folded-spline-incidence-fuzz-seed
kind: issue
title: spline_incidence's fuzz row reads a chart point off its own chart at a folded case, ε 1e-12
status: dispatched
opened: 2026-11-30
priority: P1
cost: M
branch: pcert/folded-chart-incidence
---


Found by `quad/rational-trimmed-arm`'s PR 7881 gate (hosted run 46331850324,
`test (kernel)`, ε 1e-12 row). The PR does not touch `pcurve_cache`.

## What

`geom-brep` `pcurve_cache::spline_incidence::rows::a_sample_on_the_chart_reads_on_it`
(`rows.rs` near :223), a fuzzer, fails at ε 1e-12:

    case 14 (folded): a chart point does not read on the chart: reproduce with
    CAD_FUZZ_SEED=0x9e88337b65624e3f CAD_FUZZ_EFFORT=1

A point sampled ON the chart is read as not on it, which is the incidence
read's soundness direction. Not reproduced locally; pin the seed as an
ordinary row beside the fix.

## 2026-12-23: reproduced; spec

On main `6fbcbd9eca` the seed fails in 0.2 s, in the same words:
`CAD_TOLERANCE_EPS=1e-12 CAD_FUZZ_SEED=0x9e88337b65624e3f CAD_FUZZ_EFFORT=1`.
Sixty other seeds at ε 1e-12 all pass, so its rate is under a few per
cent of runs and is not measured better than that.

- Read what the walk answers at case 14 (off, or unsettled at its visit
  cap: the row's assertion does not say which) and make the row's message
  print it.
- Find where the miss starts: the walk's search, a floor that is not a
  lower bound, or the fixture's own evaluation rounding past the band at
  ε 1e-12. A floor that is not one is a soundness defect at every ε, so
  settle that first, with a check against a dense sample.
- Fix it there. If the fixture is at fault, the evidence is an evaluation
  of the point in exact or wider arithmetic, not the size of the miss.
- Pin the case as an ordinary row. Report the failure rate over 2000
  seeds at ε 1e-12, before and after.

`the-spline-incidence-read-dives-where-its-floors-already-decide` is the
neighbouring row on the same walk.

**Letter M; review tier SINGLE, FULL**: an incidence read can answer that
a point on the chart is off it.
