---
id: a-chart-point-reads-off-its-chart-at-a-folded-spline-incidence-fuzz-seed
kind: issue
title: spline_incidence's fuzz row reads a chart point off its own chart at a folded case, ε 1e-12
status: closed
opened: 2026-11-30
priority: P1
cost: M
branch: pcert/folded-chart-incidence
pr: 9966
closed: 2026-12-23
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

## Cause and fix (`pcert/folded-chart-incidence`)

The walk answers unsettled at its visit cap, never off, and the door does
too: the sample's foot misses it. No floor is at fault. Over 2000 charts'
dives none passes a dense sample of its own cell by more than 3.4e-15, and
the floors of the cells that hold the sample stay under 1.2e-15.

The search is what misses. The chart's two parameter directions meet at a
sine of 2.5e-3 at the sample, so its cells are needles there, and neither set
the floor read (an axis-aligned box, the slab about the cell's own plane) is
as thin as a needle. Cells 1e-6 away in parameter keep a floor in band or at zero, and
the 4096 visits go to them while the sample's cell waits at depth 36. A
tilted parallelogram sheared to a sine of 1e-2 misses in the walk too, though
the door reads it on by its foot.

The floor now reads a second slab, across the cell in its own plane, normal
to its longer diagonal. The case reads on in 157 visits. Over 2000 seeds of
the fuzz row at ε 1e-12: 1 red before, 0 after, and the longest of its
400,000 walks goes from the cap to 203 visits. Pinned by
`a_sample_on_a_sheared_chart_reads_on_it`.
