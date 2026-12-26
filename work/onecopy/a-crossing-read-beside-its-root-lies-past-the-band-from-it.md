---
id: a-crossing-read-beside-its-root-lies-past-the-band-from-it
kind: issue
title: A crossing read beside its root can lie past the band from it
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `onecopy/walk-touch-spread` (PR 10371), which holds the meetings that no angle decides. A crossing at a **proved** angle is not held, and where the angle is shallow its reported point can lie past the band from the crossing, and so from another reading of it. Readers match a meeting by distance against the band (`Declared::confine`, `held_on`), so two readings of one such crossing can fail to match.

- **The walk's witness.** A witness (a span's middle, or halfway to a foot) within the zero band of the other curve is handed out at its own parameter, not at the root in its ring. `curve_pair/tangent/rows.rs`, `a_witness_beside_a_crossing_has_the_crossings_tangent`: the point reported lies `2.04z` from the crossing (`z` the band's zero).
- **The polished pair across planes.** `Polish::closest` stops where its step is small, and `σ_w/s` (the slack over the sine between the tangents) of the step's size is left. By `2√2·σ_w/s`, over the zero in two tests of `curve_pair/meet_rows.rs`:
  - `circles_on_one_sphere_meet_at_the_certified_scalar`, `z = 1e-12`: `1.9z` at `f64`; `2.4z` and `8.8z` at `Interval`;
  - `a_crossing_whose_foot_on_a_thin_ellipse_is_far_is_read_by_the_ball_about_it`, `z = 1e-9`: `1.9z`.
  - Over topo, sweep and editor-core the worst is `7.3e-6z` at ε = 1e-9 and `7.3e-3z` at 1e-12.

- **One crossing read at an end and inside.** A shallow crossing (slope 0.02) near a span's end is that end on one span and an interior point on a longer one: the two readings were `5z` apart.
- **Two proved crossings** of one pair, read on different spans: `5.99z` apart.

The last two are from the reviews of PR 10371. **Every number here is an instance that was found, and none is a ceiling**: the distance grows as the angle falls.

**What it wants** is the point put on the root, not an escalation: the crossing is well placed, and the reading stopped short of it or never went. For the witness, polish it before it is offered. For the polished pair, take further steps, or judge which part of the residue the conditioning owns (`[simple.conditioned]`).

**To retake the measurement**: at the end of `curve_pair::meet`, log for each meeting inside both spans the bound `Along::beside` gives over the box `ρ = 2e` (`curve_pair/pose.rs`, "Where the closest pair is"), the band's zero, its kind and the test's name; run geom-brep, topo, sweep and editor-core under the `ci` profile at ε = 1e-9 and 1e-12; and list every meeting whose doubled bound is past the zero. Of 1,447 polished pairs (1,469 at 1e-12) those above were all. Take the counts again before building: PR 10371 changed what `curvature_near` proves.

**Done when** each of the poses above reports a point within the band of its crossing, and a pin says so for the witness and for the polished pair.
