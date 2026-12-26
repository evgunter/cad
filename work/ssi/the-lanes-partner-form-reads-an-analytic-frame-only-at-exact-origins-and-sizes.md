---
id: the-lanes-partner-form-reads-an-analytic-frame-only-at-exact-origins-and-sizes
kind: issue
title: The spline lane's certified partner form refuses an analytic partner whose origin or size has width, so a boxed partner certifies no section
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Filed by BOXFINISH's boxed-loft lane, from its sweep of readers that take a value only where it is one
point. Read, not reproduced.

`chart_partner_form` (`crates/geom-brep/src/ssi/certify.rs`) lifts an analytic partner's frame and sizes
to `f64` for limb 3's tube. The axis and seam are read at their enclosures' middles with the turn
charged, but the origin's coordinates go through `exact`, which refuses a bracket with width
(`CHART_TUBE_PARTNER_INEXACT`), and so does a radius. A plane, sphere or cylinder that moves over a
box therefore certifies no section against a spline wall.

It is a typed refusal, so nothing wrong is certified. The fix has the shape the axis already has: the middle,
with the bracket's half-width charged to the form's residual.
