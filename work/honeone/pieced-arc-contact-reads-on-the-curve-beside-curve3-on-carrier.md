---
id: pieced-arc-contact-reads-on-the-curve-beside-curve3-on-carrier
kind: issue
title: PiecedArc::contact decides that a point is on a spiric or spline edge by its own ball walk, beside Curve3::on_carrier
status: open
opened: 2026-12-25
priority: P3
cost: M
refs: [point-to-carrier-distance-is-spelled-seven-times]
---


Cut from `point-to-carrier-distance-is-spelled-seven-times` at its re-read on 2026-12-25.

`PiecedArc::contact` (`crates/topo/src/pieced_arc.rs`) reads whether a point is on a spiric or spline boundary edge by its own walk over balls, with rows of its own, where `Curve3::on_carrier` answers for the whole carrier. First settle whether the two ask one question: the arc's is about a span, and `geom_brep::curve_pair`'s `CarrierSpan::contact` composes that from the carrier's reading.
