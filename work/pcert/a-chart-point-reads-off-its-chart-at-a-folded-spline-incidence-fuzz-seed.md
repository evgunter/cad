---
id: a-chart-point-reads-off-its-chart-at-a-folded-spline-incidence-fuzz-seed
kind: issue
title: spline_incidence's fuzz row reads a chart point off its own chart at a folded case, ε 1e-12
status: open
opened: 2026-11-30
priority: P1
cost: M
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
