---
id: a-definite-outcome-is-a-sign-whose-zero-its-doc-excludes
kind: issue
title: ShapeOutcome::Definite and SampleOutcome::Definite hold a Sign whose doc says definite non-zero (candidates by doc only)
status: closed
opened: 2026-12-06
closed: 2026-12-24
priority: P3
cost: E
---


Found by PR 8365's review (BOXFINISH arc-turn), in the class sweep for
a `Sign` whose `Zero` its constructor excludes, at a `Sign` as a
tuple-variant payload. **Candidates by doc only**: neither constructor
was traced.

- `geom_core::sym::report::ShapeOutcome::Definite(Sign)`
  (`crates/geom-core/src/sym/report.rs`, line 38): "The numeric channel
  certified a definite non-zero sign; the form was never built." A
  symbolic `Zero` is its own variant beside it.
- `geom_core::k_stats::SampleOutcome::Definite(Sign)`
  (`crates/geom-core/src/k_stats.rs`, line 2068): "A definite sign."
  `k_stats.rs` is on SCALAR's and VERDICT's paths; filed here once,
  beside its `sym` twin, rather than twice.

Owed: read each constructor; where `Zero` never reaches the payload,
row 0 is a two-valued payload (`geom_core::NonzeroSign`); where a
decided `Zero` does reach it (a definite decision of zero is a
definite outcome in the K stream's vocabulary), the doc is what is
wrong, and says so.

## Closed (2026-12-24, tracker clean-up): moot

Traced: neither doc is wrong. `sym::report::record` gives a decided Zero its own arm (`ShapeOutcome::NumericZero`) before `Definite`, so `Definite` holds only a non-zero sign, as its doc says. `k_stats::SampleOutcome::Definite` holds any decided sign, Zero among them, and its doc says "A definite sign" and no more.
