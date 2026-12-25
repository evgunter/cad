---
id: a-declared-pairs-cone-at-a-touch-turns-on-a-splines-fitted-slope
kind: issue
title: A face's cone at a touch, which decides whether a declared pair answers for it, turns on a spline edge's fitted slope
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by reading, 2026-12-24 (EMBEDGATE), while taking tier 3′'s self-touch
reading off a spline edge's end slope. **No body shows it yet.**

## The reading

A confirmed pair of faces answers for a touch that lies in the closure of their
overlap (`crates/topo/src/census.rs`, `in_overlap_closure`). Where both faces hold
the point on their boundary, that is read from each face's cone there
(`face_cone`), and the cone's two sides are its edges' directions:

- **at a vertex**, by the departure of each edge (`crate::validate::side`);
- **inside an edge**, by the edge's tangent (`curved::tangent_on_interior`).

On a spline, each is the slope of the spline. Tier 3 certifies where a spline
lies, to ε, and says nothing of its slope: a slope of `2.7·ε/h` off over a stretch
`h` is certified with it (`crates/topo/src/link/README.md`, "A spline edge's
direction").

## What it can get wrong

A cone turned by the slope can read two faces' materials as meeting where they
do not. The pair then answers for a touch that no record states, and tier 3′
passes a touch that it should name. Turned the other way, a touch that the pair
does answer for is named as unrecorded.

## Done when

- First, a body: two solids with a confirmed pair of planar faces that meet at a
  corner, one bounded there by a spline whose end slope is off.
- The direction is `census::ground::spline_direction`'s, and the wedge that reads
  the cone charges its error or refuses.
