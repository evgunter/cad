---
id: a-signed-or-mean-speed-is-read-as-a-least-one
kind: issue
title: Three readers take a speed that is not a least one for one
status: review
opened: 2026-12-24
priority: P1
cost: E
pr: 10568
branch: sectarms/a-spline-end-on-a-plane-is-met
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

## What driving them found

No answer was wrong by any of the three.

- **`Bounded::new`** now reads a floor below zero as zero, which decides
  no side of a turn (`period.rs`,
  `a_floor_below_zero_decides_no_side_of_a_turn`). An edge on a closed
  cubic with a floor decided below zero never reaches it: certification
  refuses the span first, as not forward.
- **`pace` stays, and loses no meeting.** The walk reads every box over
  the span itself whatever the reach, so a short reach leaves a crossing
  near an end unproved and refuses. Driven on spans of random cubics,
  rational and not, against a flat and a bumpy spline patch, their ends
  at, inside and past a crossing, at the reach as it is, a millionth and
  a thousand times it: 772 spans at a
  zero of 1e-6 gave 2,104 answers, none missing a meeting and no two
  reaches apart; 55 refused at the reach as it is and 96 at the shortest. In a control whose walk
  stops short of the span's ends, the same check finds lost crossings.
  What was wrong is `END_REACH`'s sentence, which had the condition on
  the speed the wrong way round. `past_end_rows::a_crossing_at_a_slow_end_is_found_or_refused`
  pins it.
- **`foot_along`** takes `param_reach`, and the whole carrier's curvature
  bound where there is none. The foot refused there before and does now,
  so no row can tell the two apart.
