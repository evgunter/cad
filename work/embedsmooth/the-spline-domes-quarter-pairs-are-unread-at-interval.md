---
id: the-spline-domes-quarter-pairs-are-unread-at-interval
kind: issue
title: The spline dome's quarter pairs are measured at f64 only; at Interval the meridian plane needs point control points
status: open
opened: 2026-12-13
priority: P3
cost: M
---


## Finding

Moved here from
`two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there`
when that row closed (2026-12-13).

The dome of `crates/step-import/tests/fixtures/spline-pole/dome.step`,
asked pair by pair as two scopes, holds every pair at `f64`
(`a_spline_walls_pole_is_read_where_its_half_bands_meet::a_spline_domes_quarters_part_at_their_pole`).
It has not been asked with the body held as enclosures (`Interval`).

- **The pole-only pairs.** They read by the plane through the pole
  (`planes_through`, at a shared vertex alone). Whether that holds at
  `Interval` has not been measured.
- **The edge-sharing pairs.** They part by the plane their meridian
  lies in. `injective::spline_plane` builds that plane only where every
  control point of the edge is a point, one value for every member, and
  the points are decided coplanar exactly. On a net held as enclosures
  wider than a point (a moved dome, for one) it builds no plane, so
  these pairs would refuse `Uncertified { shared: Edge(_), arm:
  Departure }` at the depth floor beside the pole, as they did on main
  before. Reading them there needs a plane for every member of the
  family: a plane that holds the edge only to the band
  ([`Banded`], read by value) does not serve the corner beside the
  pole, whose reading needs the side's zero exactly.
