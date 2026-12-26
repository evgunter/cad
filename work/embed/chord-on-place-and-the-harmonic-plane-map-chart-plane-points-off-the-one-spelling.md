---
id: chord-on-place-and-the-harmonic-plane-map-chart-plane-points-off-the-one-spelling
kind: issue
title: A plane's chart map of a point is still spelled inline at several sites of injective.rs, off plane_point
status: open
opened: 2026-12-20
priority: P3
cost: E
refs: [9639, a-body-over-a-document-box-spends-the-pair-budget-at-its-plane-corners]
---


Filed by EMBED's pair-chart fix pass (PR 9639), at the orchestrator's
direction. That PR disclosed these two sites as not moved; this row
schedules them.

PR 9639 makes `injective::plane_point` the one spelling of a plane's
chart map in `present_plane` and its corner reading: `(p − origin)·u_ref`
and `·v_ref`, met with a pair-level reading where there is one. Two
sites still spell a plane's chart their own way, and over a box they
read the point and the plane's origin as two lifted values:

- `chord_on`'s `place` (`crates/topo/src/injective.rs`, `let place = |x:
  Point3<Interval>|`): a point's frame coordinates on a `chart_line`'s
  axes, `w = x − origin` dotted with the references, then measured from
  the line's `p`. Its points are arbitrary (not an edge's ends), so no
  pair reading exists for them today.
- The `Harmonic` plane map (`injective.rs`, the `Surface::Plane { frame }`
  arm of the harmonic image's `of`): `origin + u_ref·p[0] + v_ref·p[1]`,
  the image's frame in space.

Each is one spelling of the chart map beside `plane_point`. Whether a
box document crosses either at width is not measured.

## Merged from `a-planes-chart-image-of-a-point-is-written-at-five-sites` (2026-12-24)

`plane_point` is the one reading this row asked for, and most of its eight
sites have moved to it. Still inline in `crates/topo/src/injective.rs`:
`chord_on`'s `place`, the harmonic image's plane map, a line's direction
beside `past.leaves` in the corner reading, the plane arm of
`chart_placement`, and `holds_in_chart`. No behaviour changes for the last
three. A direction has no origin, so it wants its own reading beside
`plane_point`.
