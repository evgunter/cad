---
id: a-carrier-join-reads-only-its-stations
kind: issue
title: edge_join's carrier reading reads each piece at its certification stations only, so a carrier that meets the other within the band at the stations and leaves it between them joins
status: open
opened: 2026-11-30
priority: P3
cost: M
---



## Finding

Filed by TANG's edge-join lane (`tang/edge-join-pair-loci`, PR 7875),
from its review.

`topo::boolean::edge_join::one_carrier` decides that two `OnPair`
pieces are one carrier by reading each piece's feet on the other's
carrier at its certification stations (`edge_join::walk`, the
`geom_brep::CERT_SAMPLES` schedule, far vertex last). Nothing bounds
the gap between stations. A piece that meets the other's carrier
within the band at every station and leaves it between them reads On,
and the join then restates it on the other carrier. That moves its
interior past the band, which `[no snapping]` forbids beyond a Zero.
Certification has the same blind spot: it meters at the same schedule.

The cases this reaches are narrow:
- A clamped spline on either side, not the other's carrier by content,
  is not read at all; that join refuses typed (`OneCarrier::Unread`).
- Two closed-form carriers of low degree share few points unless they
  are one: a line meets a conic in at most two, and two conics meet in
  at most four.
- What is left are near-coincident carriers of higher degree read at
  eight stations: a spiric oval against a circle (up to eight common
  points), or a periodic cubic against either.

A sup bound of the gap between stations (`geom::Curve3::clear_of`'s
piece walk read the other way, or a Lipschitz bound on the difference
over each step) would close it.
