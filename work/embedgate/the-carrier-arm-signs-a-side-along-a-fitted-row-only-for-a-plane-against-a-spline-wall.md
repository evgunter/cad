---
id: the-carrier-arm-signs-a-side-along-a-fitted-row-only-for-a-plane-against-a-spline-wall
kind: issue
title: The carrier arm signs a side met along a chart curve with no closed form only where the face is a spline wall
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## Finding

Where a face meets a shared edge along a chart curve with no closed form
(`Form::Row` in `crates/topo/src/injective.rs`), `sign_on` reads no carrier
along it. `injective/wall_row.rs` reads any carrier with a closed form (a plane,
a sphere, a cylinder, a cone, a torus) against a spline wall in its own chart.
One is left unsigned by the carrier arm:

- **an analytic wall** trimmed by a fitted edge, against any carrier.

Along the edge the planes through it and its graph may still part such a pair.
At the edge's end, beside a part that is not presented, nothing else is left,
and the pair refuses `Departure`.

Bodies that stop there are in PR 10438's description: donuts less bars, and
drums less balls. That PR signs them by a fact tier 3 keeps, that the edge's
image lies on the other face's surface.

## What it would take

The bound of `wall_row` needs the carrier's value and rate at the wall's image,
and the image's jet over a stretch. An analytic wall has its jet over a box
(`rect_jet`) in place of the net's.
