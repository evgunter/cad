---
id: other-hull-bounds-still-ask-the-symbolic-tier-to-mark-a-zero
kind: issue
title: Other hull bounds still ask the symbolic tier about a Zero their numbers already read
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Filed by PR 10178, from its sweep for siblings.

A margin that bounds a form over a stretch is a maximum over many coefficients, and its expression can cost the symbolic tier minutes. Where the numbers already read it Zero, the tier is asked only to mark the Zero proven. The contact reader's bounds no longer ask (`Margin::hull_bound`).

**The other hull bounds are decided as values:**

- `SectionLimbRead::HullSup` (`crates/geom-brep/src/edge_nurbs.rs`, `crates/geom-brep/src/ssi/certify.rs`), and `SectionLimbRead::HullSupChart` beside it
- `CertifyRead::TangentGapHullSup` (`crates/geom-brep/src/certify.rs`)
- `NurbsSectionRead::PlaneHull` (`crates/geom-brep/src/pair_section/spline_implicit.rs`)
- `WedgeChartRead::Span` (`crates/geom-brep/src/edge_wedge.rs`)

They were left because some of their readers use the mark: `Recorded::of` (`crates/geom-brep/src/recorded.rs`) counts a proven residual as nothing, and `edge_nurbs.rs`'s tests hold a proven `SectionLimbRead::HullSup`. Each has to be read before it moves. None was timed.

The contact reader's own touch over a wide parameter is `a-touch-over-a-box-wider-than-its-first-order-read-still-costs-gigabytes`.

Closes when each of these is read, and is decided as a bound or says at its site why it asks.
