---
id: a-spline-and-an-analytic-surface-are-not-seen-as-one-surface
kind: issue
title: A spline face and an analytic face on the same surface are not seen as one surface
status: open
opened: 2026-12-23
priority: P3
cost: H
---

## What

C8 (`crates/topo/README.md:406`). Two faces are one surface by the
carrier ladder, which has no rung between a spline and an analytic kind.
So a contact over an area between a spline cylinder and a cylinder
refuses.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

The ladder decides the pair with a margin, or the page says why a spline
is never read as an analytic surface.
