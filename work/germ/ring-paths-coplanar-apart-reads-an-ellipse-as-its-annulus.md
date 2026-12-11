---
id: ring-paths-coplanar-apart-reads-an-ellipse-as-its-annulus
kind: issue
title: ring_path's coplanar_apart reads a conic arc as the annulus between its semi-axes about its centre, so a circle inside that annulus never decides apart from an ellipse
status: open
opened: 2026-12-06
priority: P3
cost: E
---

Found by the sweep the delta review of PR 8493 (`embed/cover-gauge`)
asked for, 2026-12-06: hand-written near bounds of a conic. Filed by its
lane, not fixed there.

## What

`topo::ring_path::coplanar_apart` (`crates/topo/src/ring_path.rs`) reads
the gap between a coplanar circle and a conic arc as
`max(apart − r − outer, inner − r − apart, r − outer − apart)`, with
`(inner, outer) = (speed_lo, speed_hi)`: the conic held as the annulus
between its semi-axes about its centre, the shape
`work/embed/an-ellipse-arcs-cover-reads-zero-near-distance-anywhere-between-its-semi-axes.md`
removed from `geom::cover`. A circle lying between the semi-axes, however
far from the ellipse itself, never reads apart. It decides through
`decide("split_ring_path_coplanar_apart", …)`, so it loses power and
certifies nothing wrongly; for a circle it is exact.

## Owed

First: find which body, if any, a ring path refuses for it. Then a gap
read from the arc's cover, `Cover::range_about(Around::Circle)`, its near
distance from the circle, which reads the arc from the circle's axis line
and is exact there; the cover's point readings carry the ellipse's gauge
(`geom::cover::EllipseGauge`) since PR 8493.
