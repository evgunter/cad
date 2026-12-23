---
id: two-tangent-splines-are-found-only-by-the-certificate
kind: issue
title: Two splines have no decision that they are tangent: only the section's certificate finds the touch
status: open
opened: 2026-12-23
priority: P3
cost: H
refs: [ssi-the-chart-lane-has-no-near-tangent-pose-decision]
---

## What

Disclosed at `crates/geom-brep/README.md:318`. An analytic pair's
tangency is one question about their spines, and a spline's against an
analytic surface is a critical point of the partner's residual with the
value zero. For two splines nothing asks it, so a tangent pair is
searched and refused at the certificate rather than named at the pose.
The plane × spline half is
`ssi-the-chart-lane-has-no-near-tangent-pose-decision`.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

The pose of two splines is decided, with a margin in metres, before the
search.
