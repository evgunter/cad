---
id: the-certifying-arms-copy-their-capability-lanes-and-spline-chart-meetings
kind: issue
title: The four certifying arms of AtRestPolicy copy their capability lanes, spline_chart_meetings among them
status: open
opened: 2026-12-20
priority: P3
cost: E
---


Found by PR 9691 (the at-rest arms' finish and census bodies, one home each), while reading the five arms of `AtRestPolicy` (`crates/topo/src/props.rs`) side by side.

That PR gave the finish, census and leaf bodies one home each. It left the capability lanes alone: its brief asked only for a word on the `Interval` and `Sym` lanes, which it gives (not one spelling: a trait default cannot hold them, since the `f64`, `Probe` and dual arms answer differently, and a macro emitting associated items into two impls reads worse than the one-line constructors). But the copies reach all four certifying arms (`f64`, `Probe`, `Interval`, `Sym`), not just two:

- `spline_chart_meetings`: the same multi-line body, `Some(geom_brep::NurbsLane::certified().chart_meetings(carrier, params, chart, band))`, in all four. This is the one copied lane that is more than a constructor. It is `nurbs_lane()`'s door applied, so a home could be a generic function over `NurbsLane<T>` that each arm calls (bounded as `NurbsLane::certified` is), or the trait could read it off `Self::nurbs_lane()` if `NurbsLaneOf` carried `chart_meetings`. The dual's `None` would stay its own arm.
- `fitted_lane`, `spline_foot`, `nurbs_lane`, `shell_door`, `quad_lane`, `region_lane`: `Some(X::certified())` in all four. `section_lane` and `ssi_lane`: `None` in `Probe`, `Interval` and `Sym`. These are one-line constructors. The question is whether `CertifiedPolicy` (which already equates `QuadLane` and `RegionLane` across the certifying scalars) should own them, so a certifying scalar states its doors once.

**Owed.** One home for `spline_chart_meetings`' body, and a ruling on whether the certifying arms' constructor lanes belong to one spelling under `CertifiedPolicy`.
