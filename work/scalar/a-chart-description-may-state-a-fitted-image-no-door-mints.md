---
id: a-chart-description-may-state-a-fitted-image-no-door-mints
kind: issue
title: A Chart description may state a Fitted image, which no kernel door mints and no map restates
status: open
opened: 2026-12-14
priority: P3
---


**The state.** `geom_brep::EdgeDescriptionSpec::chart_image` takes any
`Pcurve`, so a caller can state an edge's `Chart` description as a
`Pcurve::Fitted` image. No kernel constructor does: `Fitted` is built
only for pcurve rows (the SSI trace's projection, `pcurve_cache.rs`),
and `ChartCurve` is built from a caller's stated image or from
`chart_pcurve_over` on an analytic chart (review of PR 9225, finding 7).

**Why it matters.** `Fitted` carries the OQ4 identity as its entry
requirement, a construction fact a caller's statement does not
establish (`Pcurve::General`'s doc draws exactly that line). A
motion carries such an image as it is, since it changes no parameter.

**What a fix decides.** Whether the description door refuses a stated
`Fitted` image (a caller stating a net states a `General` one), so the
type's reachable states match the doors', or whether a stated fit is a
legitimate statement every map must carry.
