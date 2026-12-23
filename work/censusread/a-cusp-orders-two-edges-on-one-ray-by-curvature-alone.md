---
id: a-cusp-orders-two-edges-on-one-ray-by-curvature-alone
kind: issue
title: The link's cusp orders two edges on one ray by their curvature difference, which bounds nothing past second order
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by LEVER's corners unit (2026-12-23), by reading.
`crates/topo/src/link/second_order.rs`, `cusp`, orders two edges of one face
that leave along one ray by the difference of their curvatures. Nothing
bounds what is left out, so over a real extent the order can be the wrong
one. The witness is on PR 9905: a 10 by 1 ellipse against a circle whose
curvature differs by 1e-8 per metre reads inside, and stands at most 5e-13 m
inside and then 8.9e-3 m outside.

Ev approved the reading for a side between two edges out of a point on
PR 9905, decision 2 (`crates/geom-core/README.md`, "*Two edges out of one
point*", on PR 7948's branch). LEVER's unit `lever/corner-side` builds it
in `geom-brep`; this reader then takes it. Not run on a body.
