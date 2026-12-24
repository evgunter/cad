---
id: a-signed-or-mean-speed-is-read-as-a-least-one
kind: issue
title: Three readers take a speed that is not a least one for one
status: open
opened: 2026-12-24
priority: P1
cost: E
---

Found by the reviewer of PR 10377, whose fault these share: a length is
taken to a parameter step at a speed that is not a lower bound. All three
are read and none is driven.

- `geom-core/src/period.rs`, `Bounded::new` takes the magnitude of its
  least speed, so a floor of `-F`, which bounds nothing, reads as the
  bound `F`. **Its callers do not answer wrong by it.** An ellipse's and
  a spiric's floors are positive (`geom::carrier_speed::speed_inf_between`),
  and a chart's is held at zero or more (`pcurve_cache.rs`,
  `azimuth_lever_inf`). A closed cubic's may be negative, but
  certification asks first that its span run forward
  (`Extent::forward_by_arc`): at a floor not above zero that passes only
  by a chord past the band, and the rest of the loop joins the same two
  points, so `Short` is true there. The door itself refuses no such pair.
- `geom-brep/src/curve_face/spline_face.rs`, `pace`: the larger of the
  carrier's least speed and its mean one over the span. The reach past an
  end (`END_REACH`) divides by it, so it is a parameter step of less than
  the length it names where the carrier runs slower than that at the end. The module says that no
  answer but a refusal rests on that size.
- `geom-brep/src/pair_section.rs`, `foot_along`: the run its curvature is
  read over is the escalation over `speed_range`'s floor, unchecked. At a
  negative floor the run is reversed. The curvature then divides by the
  floor held at zero, so it reads infinite and the foot refuses.

The fix for each is `geom::carrier_speed::param_reach`'s: a floor not
shown positive gives no parameter step.
