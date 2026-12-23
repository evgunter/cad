---
id: the-doors-per-coordinate-reading-admits-an-in-plane-residual-of-eps-over-sin-theta-on-a-skewed-chart
kind: issue
title: the projection door's per-coordinate reading admits an in-plane residual up to ε/sin θ on a skewed chart
status: open
opened: 2026-12-19
priority: P2
cost: M
design: true
---


The reading door (`crates/geom-brep/src/stopped_foot.rs:153`, `stationary`) takes a surface run's best iterate as a foot where each free along-residual decides zero at the band. The residuals are formed per parameter (`crates/geom/src/surfaces/projection.rs:331`, `iterate_at`): `S_u·r/|S_u|` and `S_v·r/|S_v|`, each read alone. Where `S_u` and `S_v` meet at an angle θ, the residual's component in the tangent plane can be as large as `ε/sin θ` while both readings are zero.

The review of PR 9446 (second delta read, `review/PR-9446/delta-report-2.md` on `oneround/review-loop-stops-628236f3`, NOTE A) demonstrated it on a planar patch with θ = 1e-3 rad and a point 1e-6 m above it: an iterate 9.0e-7 m from the true foot reads along `(1.1e-16, 9.0e-10)` and the door accepts it as a `Foot` at band 1e-9. The projector itself converges to the exact foot there, so it reaches a consumer only through a run that stopped on a skewed chart with such an iterate as its best, and only a `Foot` holder (a seed, a normal): `FootOn` also reads the distance.

The design round's claim ("the along-curve residual, per free coordinate on a surface, within ε", `analysis/design-fork/oneround-loop-stops`) is a per-parameter rule. The question for the record: should the rule be the residual in the tangent plane (`|r − (r·n)n|` at the band, or the per-coordinate readings through the inverse metric), so that a chart's skew cannot widen what the band admits?

Done when: a ruling answers that, and the door reads what it decides, with a row on a skewed chart.
