---
id: a-curve-two-parts-read-as-two-kinds-is-reported-as-one
kind: issue
title: step-import: a spline that two parts read as two kinds of curve has one promotion record, of whichever reading fits worse
status: open
opened: 2026-12-26
priority: P3
cost: E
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
