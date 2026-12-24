---
id: the-carrier-arm-signs-a-side-along-a-fitted-row-only-for-a-plane-against-a-spline-wall
kind: issue
title: The carrier arm signs a side met along a chart curve with no closed form only where the carrier is a plane and the face a spline wall
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## Finding

Where a face meets a shared edge along a chart curve with no closed form
(`Form::Row` in `crates/topo/src/injective.rs`), `sign_on` reads no carrier
along it. `injective/wall_row.rs` reads one pair of kinds: a plane against a
spline wall in its own chart. Two are left unsigned by the carrier arm:

- **a curved carrier** (cylinder, cone, sphere, torus) against a spline wall
  along a fitted edge;
- **an analytic wall** trimmed by a fitted edge, against any carrier, a plane
  included.

Along the edge the planes through it and its graph may still part such a pair.
At the edge's end, beside a part that is not presented, nothing else is left,
and the pair refuses `Departure`.

No body is known to stop there: it was read off the code when the plane was
built (PR 10466).

## What it would take

The bound of `wall_row` needs the carrier's value and gradient at the wall's
image, and the image's jet over a stretch. A curved carrier has the first two,
with the gradient enclosed over the stretch and not constant. An analytic wall
has its jet over a box (`rect_jet`) in place of the net's.
