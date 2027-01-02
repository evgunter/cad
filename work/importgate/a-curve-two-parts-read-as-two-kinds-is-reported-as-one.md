---
id: a-curve-two-parts-read-as-two-kinds-is-reported-as-one
kind: issue
title: step-import: a spline that two parts read as two kinds of curve has one promotion record, of whichever reading fits worse
status: closed
opened: 2026-12-26
priority: P3
cost: E
closed: 2026-12-27
pr: 11932
---

Found by the review of PR 11366 (NOTE 3), by inspection; not run.

## What

`Within::nurbs` (`crates/step-import/src/entities.rs`) records a curve's
promotion once, by the curve's id, and keeps the reading with the larger
residual. Where two parts read one spline at two bands or in two units, one
may read it as a line and the other as a circle. The record then names one
kind, and nothing says that the other part holds the other. A surface that
two parts share is reported for each part's reading.

## What would close it

Key the record by the curve and the kind, with the larger residual for each.
`promotion_carried` (`crates/step-import/src/lib.rs`) decides whether a
record stands by the curve alone, so it has to look at the kind as well.

## Closed

The promotion records and what the built edges hold (`CurveHolders`,
`crates/step-import/src/build.rs`) are both keyed by the curve and the kind it
was read as. `a_curve_two_parts_read_as_two_kinds_is_reported_as_both`
(`crates/step-import/tests/curve_promotion_report.rs`) imports two parts that
print one plate with a side that bows 1 mm: a circle at 1 nm and a line at
2 mm, and both are reported.
