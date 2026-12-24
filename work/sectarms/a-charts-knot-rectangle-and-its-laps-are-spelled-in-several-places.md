---
id: a-charts-knot-rectangle-and-its-laps-are-spelled-in-several-places
kind: issue
title: A chart's knot rectangle and its lap arithmetic are each written in several places of geom-brep
status: open
opened: 2026-12-23
cost: E
priority: P3
---


Found by the review of PR 10162.

The knot rectangle of a chart is read by `chart_cover::laps::rectangle`
and again in `crates/geom-brep/src/chart_cover.rs`,
`crates/geom-brep/src/ssi/implicit_chart.rs`,
`crates/geom-brep/src/ssi/residual.rs` and
`crates/geom-brep/src/edge_nurbs.rs`, each from the two knot vectors'
domains. Moving a chart coordinate by whole laps is done in
`chart_cover::laps::Laps` and by `geom_core::period::Period`.

Nothing is wrong today. A later change to how a lap rounds, or to what
the rectangle of a chart is, would have to be made in each.

## Done when

One function reads the rectangle, and either one type does the lap
arithmetic or each says why it is not the other.
