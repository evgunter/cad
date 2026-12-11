---
id: a-points-distance-from-a-torus-is-spelled-three-times
kind: issue
title: A point's distance from a torus is spelled three times: carrier_distance, carrier_pair::torus_distance, solid_contain::torus_elevation
status: open
opened: 2026-12-11
priority: P3
cost: C
---


Found building `geom_brep::claim` (`oneround/claim-types`), whose Some
door reads a torus point through the first of these:

- `geom_brep::curve_face::carrier_distance::distance`, the torus arm:
  `√((ρ − R)² + h²) − r`, signed, with its foot and normal;
- `topo::boolean::carrier_pair::torus_distance`: the same, its
  magnitude, read by `torus_pair_witnessed` (the one place that reads
  known points today);
- `topo::solid_contain::torus_elevation` (through
  `topo::contain`'s torus carrier): the same, signed.

The face-pair door's unit, which converts `torus_pair_witnessed` onto
the Some door, deletes `torus_distance`; `torus_elevation` is
containment's, and is a second spelling of the carrier's distance
beside `carrier_distance` until it reads it.
