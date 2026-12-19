---
id: step-imports-spline-end-param-is-a-stored-curve-foot-outside-the-door
kind: issue
title: step-import's spline_end_param is a fourth stored curve foot outside the solved-value door
status: open
opened: 2026-12-13
priority: P2
---


Found by PR 9203's review (`one-foot-on-a-carrier`). `step-import`'s `spline_end_param` (`crates/step-import/src/build.rs:1446-1465`) stores a built spline edge's end parameter from `NurbsCurve3::project_from_seed`, Newton's `f64` foot, with no enclosure and no admission: a fourth stored foot on a carrier beside the three PR 9203 folded into `geom::Curve3::settle_foot`. The interval it builds is then ordered by a bare `t1 <= t0` (`build.rs:2751`), an `f64` comparison of two proposed values. What it would take: the end read through `Curve3::settle_foot` (posed, bracketed, admitted at `T`), and the order decided for every candidate within the two feet's reaches.
