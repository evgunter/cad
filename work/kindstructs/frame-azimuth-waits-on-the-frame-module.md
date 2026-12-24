---
id: frame-azimuth-waits-on-the-frame-module
kind: issue
title: An angle about a frame is still read by hand at a few sites beside Frame::azimuth and Conic::param_in
status: open
opened: 2026-11-03
refs: [6463]
priority: P3
cost: E
---

Trimmed 2026-12-24. `Frame::azimuth(p)` (`crates/geom/src/frame.rs`), which this row first waited on, landed. What remains is the sites that read a point's or a vector's direction in a frame by hand, `Azimuth::of(w·v_ref, w·u_ref)` or `atan2`, each to be read through a `Frame`, a circle's `param_in`, or a vector door if one is wanted.

- `crates/topo/src/rim_wedge.rs`: three `atan2` sites (`locus_param` and two more), marked `atan2: awaits-6443`. PR 6443 merged on 2026-11-03, so they can move now that `Rim` holds a `geom::Circle`. The `awaits-6443` class in `scripts/gates/atan2-sites.sh` then goes too.
- `crates/geom-brep/src/curve_face/circle_torus.rs`, `theta0` (a vector's direction).
- `crates/geom-brep/src/curve_pair/pose.rs`, the `toward` read.
- `crates/geom-brep/src/edge_nurbs.rs`, the seam read.
- `crates/geom-brep/src/pcurve_cache.rs`, about ten `Azimuth::of(x.dot(cv), x.dot(u_ref))` placements.
- `crates/step-import/src/recognize_curve.rs`, the two step reads.

Sweep `Azimuth::of(` with `.dot(` on both arguments, over multi-line calls too; `scripts/gates/atan2-sites.sh` cannot see it, as its header says.

## Merged from circle-frame-structs-re-spell-geom-circle

That row found four structs re-spelling `geom::Circle`. All four are done or gone; `rim_wedge.rs`'s hand-read angle, above, is its remainder.
