---
id: a-point-direction-read-about-a-circles-centre-names-an-angle-on-its-axis-at-readers-that-spell-it-themselves
kind: issue
title: Readers that spell a point's angle about a circle's or frame's centre themselves (Azimuth::of(..).near, Frame::azimuth(p).near) name an angle on the axis, where Curve3::nearest answers Every
status: open
opened: 2026-12-14
priority: P2
cost: M
---


Found by the review of PR 9222 (`conic/axis-nearest`, 2026-12-14).

**The blind spot.** PR 9222 made `Curve3::nearest` answer
`Nearest::Every` where a point's direction about a circle's centre has
no angle to read (`Azimuth::is_undirected`). It swept the readers of
`Curve3::nearest` and of `Curve3::param_near`. It did not sweep the
readers that form the direction themselves and read its angle:
`Azimuth::of(..).near(..)`, `Frame::azimuth(p).near(..)`, or
`Conic::azimuth(p)` called directly.

For a point on the axis, each of these reads `near`'s reference at
`f64` and a whole turn at an enclosure, the defect PR 9222 removed from
`Curve3::nearest`. None has been audited. Each needs a disposition:
- the point lies on the carrier by construction;
- the angle is only a seed, read again;
- or it is a reading that names an arbitrary point.

The sites outside `geom`'s `curves/conic*` (file and function, at
`main` on 2026-12-14; tests excluded).

A point's direction about a frame or conic, read near a reference:
- `geom-brep` `curve_face/pose.rs` (`conic.azimuth(cone.0).near(mid)`)
- `geom-brep` `curve_pair/pose/window.rs` (`.azimuth(q)`)
- `geom-brep` `pair_section/ruling.rs` (two `frame.azimuth(..).near(..)`)
- `geom-brep` `pair_section/winds.rs` (`frame.azimuth(p)`, `chan.azimuth(net.eval(..)).near(..)`)
- `geom-brep` `curve_face/circle_torus.rs` (`Azimuth::of(w_perp·v_ref, w_perp·u_ref).near(middle)`)
- `step-import` `geometry.rs` (`carrier.azimuth(p)`)
- `step-import` `normalize/singularity.rs` (`frame.azimuth(p).near(0.0)`, `.azimuth(q)`)
- `step-import` `recognize_curve.rs` (`Azimuth::of(y, x).near(start)`)
- `sweep` `blend/surgery.rs` (`self.frame().azimuth(q).near(..)`, `c.frame().azimuth(..).near(lo)`)
- `topo` `chord_join.rs` (`self.conic().azimuth(p).near(0)`)
- `topo` `injective.rs` (`frame.azimuth(image).about_middle()`)
- `topo` `ring_path/cone_islands.rs` (`c.conic().unwrap().azimuth(p).near(0.0)`)

A point offset's components dotted onto a frame, read as an angle:
- `geom-brep` `pcurve_cache.rs`: about twelve `Azimuth::of(x·cv, x·u_ref)` sites, among them the circle-chart reader near line 8250
- `geom-brep` `edge_nurbs.rs` (`Azimuth::of(d·v_ref, d·u_ref).principal`)
- `geom-brep` `curve_pair/pose.rs` (`Azimuth::of(w·v_ref, w·u_ref).principal_as`)

A point's direction about a circle's centre, formed as a vector with no
angle named:
- `topo` `clearance/part_distance.rs` (`farthest_from_edge`'s circle arm:
  the stretch's radial vectors about the centre, held against the arc's
  two ends by cross products). Disposition: audited, sound on the axis. A
  stretch whose radial length is not decided above zero reads `None`
  before any direction is taken (the row
  `a_piece_is_read_against_an_edge_only_where_its_feet_lie_in_its_span`,
  "through the axis"). It is a member because it spells the direction
  itself, under its own conic-gate scope on the circle's centre.

Angles formed from a sine and a cosine, not from a point, are left out:
`circle_roots`, `curve_face/pose.rs`'s harmonic `phi`, `props/curved.rs`,
`editor-core` `eval/wire.rs`, `mate/solve.rs`, `mesh`, and `chart_point.rs`.

**The pattern that found these:** `git grep -E 'Azimuth::of\(|\.azimuth\('`
outside `curves/conic*`, `azimuth.rs`, tests and comments.

**What that pattern cannot match:** an angle read by `atan2`
spelled directly. Running `git grep -n 'atan2('` over library code is
the second pass this row owes.
