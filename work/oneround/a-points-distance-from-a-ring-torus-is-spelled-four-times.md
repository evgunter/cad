---
id: a-points-distance-from-a-ring-torus-is-spelled-four-times
kind: issue
title: "A point's distance from a ring torus is spelled four times: the cover's reading, carrier_distance, carrier_pair::torus_distance, solid_contain::torus_elevation"
status: open
opened: 2026-12-11
priority: P3
cost: C
---


Found building `geom_brep::claim` (`oneround/claim-types`), whose doors
read a torus through a fourth, the cover's own reading
(`geom::cover::Cover::stand_off_range`, about the core circle, exact on
a point's cover). A point's distance from a ring torus,
`√((ρ − R)² + h²) − r`, is also spelled:

- `geom_brep::curve_face::carrier_distance::distance`, the torus arm,
  signed, with its foot and normal;
- `topo::boolean::carrier_pair::torus_distance`: its magnitude, read by
  `torus_pair_witnessed` (the one place that reads known points today);
- `topo::solid_contain::torus_elevation` (through `topo::contain`'s
  torus carrier), signed.

The face-pair door's unit, which converts `torus_pair_witnessed` onto
the Some door, deletes `torus_distance`; the other two are a point's
distance beside the cover's reading until they read it or it reads
them.

**The same holds for the plane, the sphere and the cylinder** (a review
of PR 9004): `claim::some_as` reads a point's signed stand-off as
`Cover::stand_off_range` over the point's own one-point cover, exact
there, which is one more spelling of each beside
`carrier_distance::distance`'s plane, sphere and cylinder arms. The
point reading's natural home is the unit that reads points per carrier
kind (the parent row's "a point's signed stand-off per carrier kind");
it chooses the one home and points the others at it.
