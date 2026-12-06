---
id: a-sphere-section-edge-within-the-band-of-its-partner-refuses-its-departure
kind: issue
title: An edge lying within the band of its partner sphere over its whole span refuses its departure (tilted_sphere_pair δ 1e-4), where the uncharged tangent read a side
status: open
opened: 2026-12-06
priority: P2
cost: M
---


Found by `review-curved-refuses-the-germ-plane-invariant-since-7920`'s lane (branch `splice/germ-plane-since-7920`), which reads a bound's side at a shared vertex by where it goes past the vertex (`geom_brep::curve_face::carrier_distance::departure`).

## What

`sweep`'s `tilted_sphere_pair::a_section_passing_near_a_pole_or_through_it_builds`, at δ = 1e-4 (default ε), refuses `Escalated { Coincidence(SectorSide) }` on `curve_face_departure`, margin 9.61e-9 in the band (1e-9, 1e-8). It built before.

The edge is a circle arc of 1.4e-4 rad (parameters 1.57066 → 1.57080), read against a sphere from its vertex. Its distance from the sphere, at tenths of its span from the vertex: 0, 9.6e-11, 3.8e-10, 8.6e-10, 1.5e-9, 2.4e-9, 3.5e-9, 4.7e-9, 6.1e-9, 7.8e-9, 9.61e-9. So the whole edge stays inside the band. No point of it is decided off the sphere, and the run reading cannot certify it on the sphere either. The tangent-plane reading this replaced decided a side from the arc's first-order departure at its reach. That was a guess the row survived: the edge never stands clear of the sphere by the band.

## Question

Whether a bound whose whole edge stays in the band of its partner, short of the zero band, refuses (as now), or is read as on the partner. That is a ruling on the end rule's reach (`crates/geom-brep/README.md`, C5), so it is Ev's.
