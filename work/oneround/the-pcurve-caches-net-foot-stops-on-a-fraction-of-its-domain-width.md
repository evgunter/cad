---
id: the-pcurve-caches-net-foot-stops-on-a-fraction-of-its-domain-width
kind: issue
title: the pcurve cache's Net::foot stops on 1e-12 of its domain width, outside the projectors' claim
status: open
opened: 2026-12-18
priority: P2
cost: M
---


`crates/geom-brep/src/pcurve_cache/spline_incidence.rs` `Net::foot` (around line 641) is a third chart projector beside `geom`'s two: twelve Gauss–Newton steps (`STEPS`), stopping where a step is under `1e-12 × ` the parameter domain's width (`tiny`). PR 9446 brought `geom`'s projectors under one claim (no ε in the projector, a residual formed locally, one reading door in `geom_brep::stopped_foot` that reads the residual along the surface at the caller's band). `Net::foot` stays outside it: its stop is parameter-relative, so it is not the absolute-length defect that PR fixed, but it is a stop that stands for a tolerance, it forms its residual in world coordinates, and what it hands back is read without the door.

Its consumer is the spline incidence lane's net walk. The review of PR 9446 (`review/PR-9446/report.md` on `oneround/review-loop-stops-628236f3`, S4) found it; it was left out of that PR to keep its scope to the projectors the design round covered.

Done when: `Net::foot` either goes through `geom`'s projector and the door, or states (in its doc and a row) why its own stop is a different claim, with its residual formed locally.
