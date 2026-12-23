---
id: a-spline-crossing-on-a-trim-edge-within-its-reach-refuses
kind: issue
title: A spline edge's crossing whose reach holds a trim edge refuses, where an edge-edge meeting over the reach would place it
status: closed
opened: 2026-11-24
priority: P1
branch: scalar/a-crossings-trim-side-is-asked-of-the-curve-against-the-edge
closed: 2026-12-23
pr: 9799
---


Found by the crossing-parameter unit (`a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge`), 2026-11-25; restated 2026-12-02 on main's rebuilt readers. The row `contain::reach_rows::a_shallow_crossings_containment_answers_one_way_or_refuses` pins the refusal.

`topo::contain::placed_within_reach` reads a searched crossing against a face's trim for every parameter its check admits: an interior or exterior answer holds where the point is off every boundary cell by the band's escalation plus the reach, and a boundary answer (`OnEdge`, `OnVertex`) holds only where the reach is inside the band's zero and the point reads zero with the zero moved in by it. Its callers are `boolean::face_reading::face_crossings` (every crossing the curve × face table finds strictly inside a span, on a plane and on a curved face) and `boolean::reduce`'s `spline_interior`.

A ring composite's reach is the stretch on which a point reads ON, the band's zero over the crossing's sine or more (`geom_brep::curve_face::composite::walk`'s `reach`), so it is never inside the zero: **every spline edge's crossing that lands on a trim edge or a trim vertex of an analytic face refuses** (`Unsettled::Reach`), and one within about `(1 + 1/sin)` escalations of the trim escalates. Before the reach was carried these read `OnEdge` or `OnVertex` at whichever parameter the search stopped on. The same holds for a crossing an end's run joins to its edge's end where the face's boundary cuts the run (`face_reading::joined_on_face`, SPLICE's reading): the run from an ON end to the root is inside the root's reach, so an edge that cuts the run is within it, and which side of the edge the root stands on is not the same at every candidate. `joined_on_face` refuses a searched root with a reach there (`Unsettled::Reach`), whichever side the proposed candidate reads: the end vertex's answer (the root past the run, in the end's stretch, or in a piece off the face) has no containment after it, so it is refused where it would be given and not downstream. SPLICE's rows `boolean::reduce::end_rule_rows::the_spline_count_reads_a_joined_end_through_the_trim` and `a_joined_ends_searched_root_reads_at_a_dual_as_its_base_build` read a pierce `2K·ε` inside the edge there, and `a_joined_ends_searched_root_off_the_face_is_the_ends_through_the_door` (now `a_joined_ends_searched_root_across_the_trim_refuses_from_either_side`) read the end's vertex `2K·ε` outside it; all three state the refusal now. The design of that reading (a joined end the trim cuts is read at the root's own place) and DL5.2 pull apart on every fixture of that shape; which gives is SPLICE's and Ev's to say, and the re-posing below is the way both hold.

**How wide the class is** (PR 7746's second review, F5). With a lever stated a reach is at least the band's zero: on a plane it is `zero / sin(angle)`, measured at 1.0000 of the true stretch. `Reach::bands` gives a boundary band only where the reach is under the zero, and `Along::decide_every` answers "within" only where chord and reach together are. So the refusal does not need a shallow crossing: **every searched crossing that lands on a trim edge or a trim vertex of the face refuses, at any angle**. Aligned models make these: a spline-bounded body and a box resting on one plane, where the spline edge meets the box's side face on that face's bottom edge. The row `boolean::planar_lane_carrier_rows::an_arc_crossing_a_face_on_its_trim_edge_refuses_within_its_reach` states it on two such bodies (the Bézier arc sheet and a brick resting on the sheet's plane; the arc crosses the brick's face steeply, at `t = 5/6`), and `boolean::face_reading_rows::a_spline_crossing_within_its_reach_of_the_trim_refuses` states it at the face reading, with the window it records. The suites that build whole bodies (python, demos) had not run on the PR's head when this was written, so how many bodies of the corpus this refuses is not measured.

That is the allowance reading of DL5.2. The other reading the rule offers builds these bodies: ask the model whether the TRIM EDGE lies within the band of the carrier over the crossing's stretch (an edge against edge meeting, `geom_brep::curve_pair`), and if it does, store THAT meeting's parameter, a place the model determines up to its own band, in place of the crossing's. What it costs: the face reading calls the curve-pair meeting on the stretch and re-poses the split point, and that meeting's own readers (the split's interiority on both edges) take its reach.

## The walk's bracket, measured (PR 8161's reviews, 2026-12-04)

Could the composite state its walk's adjacent-scalar bracket as its reach, as the conic's door now does? Measured, no. A reviewer scanned the exact residual on point intervals around the walk's bracket:

| fixture | sine | the `f64` residual's root, in zero bands from the walk's bracket | the exact root proved within |
|---|---|---|---|
| torus 100 × 0.1 | `1e-3` | −12.097 | [−12.20, −12.02] |
| torus 100 × 0.01 (thin) | `1e-3` | +3.298 | [3.28, 3.32] |

So the walk's bracket is an enclosure of the CERTIFIED FORM's root, and of neither the residual's root nor the model's: they stand bands away from it. The second review's reading of the cause: the rounded Bernstein form's evaluation noise (its coefficients are of order `R⁴`) amplified by `1 / sine`.

Stating that bracket as the composite's reach would be unsound. The unit that narrows the composite's reach must first bound the form's evaluation rounding, or mint its bracket on the metred residual.

## Re-measured on main `3220734c95`, and built (2026-12-13)

PR 8520 (SPLICE, merged 2026-12-06, after the table above) poses the torus form about the tube's core, so the dozen-band gap is gone. The walk's bracket still is not an enclosure of the model's root. Exact rational arithmetic on the model's `f64` data (`composite::enclosure_rows`), eleven fixtures (planes at sines `10⁻²`, `10⁻³`, `0.7`; tori 100 × 0.1, 100 × 0.01, 10 × 0.01, 2 × 0.5, sines `10⁻³` to `0.7`; a 1 km cylinder at `10⁻²` and `10⁻³`):

| bracket | `f64`: encloses the exact root | `f64`: worst miss | `Interval` (point data): encloses | `Interval`: width |
|---|---|---|---|---|
| the walk's, on the form | planes only | 0.016 bands (1 km cylinder, `10⁻³`) | every fixture with a root | up to 12 219 bands (torus 100 × 0.1, `10⁻³`); the thin torus refuses |
| closed on the metred residual | planes at `10⁻²`, `10⁻³` | 0.057 bands (the same cylinder) | every fixture | 3·10⁻⁵ to 1.2 bands |

At `f64` neither adjacent-scalar bracket holds the exact root: the misses are the `f64` rounding of the form and of the residual, which DESIGN `[simple.conditioned]` does not charge at `f64`. So the brief's first option (bound the form's rounding and widen) is excluded at `f64` by that clause. The second is what the clause asks for ("a formula ... that loses digits is re-posed"), and it is what PR 9147 (`scalar/the-composite-states-its-enclosure`) builds: the bracket is minted on the residual's proved sign change, the door reads it again at its ends, and the reach is the bracket's length.

## F1 build, measurement (c): the f64 monotone verdict (2026-12-13)

The F1 brief (`briefs/f1-build-the-composite-places-a-shallow-root.md` @ `9f6641a4ce`) asks first whether `spline_composite_slope`, the walk's `f64` verdict that a piece is monotone, can be misread past `R`, and to stop before building if it can. Measured on `716eb3b89` (the fix-pass head with main merged), by a probe that was not kept.

**Method.** A straight cubic leaves a torus's outer equator at sine `s`, for rings 100 × 0.1, 100 × 0.01 and 10 × 1 at the origin, and 2 × 0.5 and 100 × 0.1 900 m out, with `s` from 0.5 down to `10⁻⁶`. The f64 and Interval (point data) pieces are cut in lockstep about the crossing, as the walk cuts, down to the piece where the f64 walk first reads monotone. That piece's slope row is then read at Interval, where a proved sign is the exact row's. `L` is the far control point's distance plus the frame origin's plus `R + r`.

| ring | the f64 verdict is proved at Interval up to | first unproved at |
|---|---|---|
| 100 × 0.1 | `L ÷ s` = 2.0·10⁶ (s = 10⁻⁴) | 2.0·10⁷ (s = 10⁻⁵): the whole span |
| 100 × 0.01 | 2.0·10⁶ | 2.0·10⁷ |
| 10 × 1 | 2.2·10⁶ (s = 10⁻⁵) | 2.2·10⁷ (s = 10⁻⁶) |
| 2 × 0.5, 900 m out | 1.8·10⁸ (s = 10⁻⁵) | 1.8·10⁹ (s = 10⁻⁶) |
| 100 × 0.1, 900 m out | 1.8·10⁷ (s = 10⁻⁴) | 1.8·10⁸ (s = 10⁻⁵) |

- **The proved sign never disagreed with the f64 sign.** No wrong verdict was found.
- A second probe built double crossings: a cubic dipping 20 to 50 nm into those tubes and out, over 1 mm to 1 m. The f64 walk found both crossings on all 64 fixtures. The Interval walk found one and a window on two of them.

**Reading.**
- The verdict's provability does not depend on ε: no band enters it.
- `R = 5.07·10¹⁵ · ε`, which is 5.1·10³ m at ε 1e-12, 5.1·10⁶ at 1e-9 and 5.1·10⁹ at 1e-6.
- So the f64 monotone verdict is unproved (it rests on its rounding) from about `L ÷ s ≈ 10⁷`. That is past `R` at 1e-12 and 1e-9, and well inside `R` at 1e-6.
- The shallow tier's premise ("the slope is decided of one sign across the bracket, so the bracket holds one meeting") would rest on that verdict wherever `L ÷ s` passes about 10⁷.
- Under the brief's stop condition, I read this as "can be misread": nothing in the arithmetic supports the verdict there, though no misread was exhibited. The slope then owes its own pose. Stopped here; nothing of the F1 build is written.

### What the slope's lever is (2026-12-13, after the ruling "read (c) as can")

Measured on the same fixtures, at the walk's verdict piece (here the whole span), by a probe that was not kept:

- **The slope row's own conditioning is not it.** `κ = max(|N′|·|D| + |N|·|D′|) ÷ min|N′D − ND′|` over the row's coefficients is 1.6 to 1.7 on every fixture, provable or not.
- **The composed rows' rounding is.** The numerator row's Interval width `W` (form units) is fixed per surface and placement, independent of the sine: 1.15·10⁻⁵ on the 100 × 0.1 ring, 1.45·10⁻⁹ on 10 × 1, 3·10⁻¹² on 2 × 0.5 900 m out. The slope row's width is about 24 `W`. The least slope coefficient `m` scales with the sine.
- **The verdict stops being provable where `16·W ÷ m` passes 1**, on all 20 fixtures:

| ring | last proved: `16W/m` | first unproved: `16W/m` |
|---|---|---|
| 100 × 0.1 (origin and 900 m out) | 0.058 (s = 10⁻⁴) | 5.7 (s = 10⁻⁵) |
| 10 × 1 | 0.06 (s = 10⁻⁵) | 5.9 (s = 10⁻⁶) |
| 2 × 0.5, 900 m out | 0.024 (s = 10⁻⁵) | 2.5 (s = 10⁻⁶) |

So the slope's lever is the magnitude the *composition's* rounding scales with (the canonical form's terms over the posed hull), over the slope's least coefficient. That magnitude is not available to an `f64` walk as it stands:

- it can be read as the rows' Interval width (an `f64` run reading `Interval`: the question the orchestrator puts to Ev);
- or it can come from a term majorant written into `geom_core::spline::compose` (`piece_rows` returning, beside the rows, a bound on their terms' magnitude);
- or it can come from a geometric bound from the frame's origin. For a torus posed about its core, that overstates the terms by orders of magnitude and sends crossings to `Stretch` that are provable.

Which of these to build is a design choice the ruling does not settle. Stopped again, before writing code.

## Ruled (PR 9181, 2026-12-14): the re-posing, for every crossing

Ev approved `[ev]` PR 9181. DL5.2 now says:
- A decision about where a crossing's root stands against a feature, whether searched or closed form, at every scalar, is asked of the model with none of the crossing's sine in it.
- For a trim edge that means whether the curve comes within the band of the edge.
  - **Within the band:** the root and the edge are one meeting, which is the answer and where the body is split.
  - **Shown apart:** the side is read at the stored number.
  - **Neither:** it refuses as unresolved at the band.

This is the re-posing this row names, now for every crossing, not only searched ones.

**The unit.**
- Wire the boundary pass's curve × edge meeting (`geom_brep::curve_pair::meet`, reached from `curve_face::read`/`located`) ahead of `contain::placed_within_reach` at:
  - `topo::boolean::face_reading::face_crossings` (`crates/topo/src/boolean/face_reading.rs:334`);
  - `reduce`'s spline-interior arm (`crates/topo/src/boolean/reduce.rs:4314`);
  - `face_reading::joined_on_face`.
- A meeting found within the band is the crossing's answer and its split point. That meeting is itself a searched root, claiming which meeting.
- Re-word `crates/geom-brep/README.md`'s `curve_face::Stored` paragraph with the code ("placed … in a face's trim … for every candidate within the reach").

**Measure before landing.**
- **The new refusal zone.** Where the curve passes a trim edge between ε and Kε away, the reading refuses. For a curve leaving across the edge, that is a root (K−1)ε ÷ sine wide: 1 to 10 µm from the edge at sine 1e-3 and the default ε. Those read "inside" today. Count the suite and tour rows that fall there, and report the count before landing.
- **`meet` for a curve nearly parallel to an edge.** It has its own pose there. Check its answer and its cost per crossing per boundary edge.
- **The 56-band body against the exact oracle.**

PR 9147's guard stays until this unit and its two siblings land (`the-composites-root-pose-and-stretch-are-an-interim-the-9181-ruling-retires`).

## Re-measured on main `4dee0a21d8`, and stopped (2026-12-22)

The trim-side unit's brief asks that its premises hold before anything is built. One does not, so nothing is built. The ruling above still has work to do; what it buys, and what it costs first, is not what the brief says. The probes here were not kept.

**The false premise: "a crossing that lands on a trim edge still refuses `Unsettled::Reach`, and three rows pin that".** PR 9147 (merged 2026-12-14) made the composite's reach its bracket's length, inside the band's zero, and its commits `ffb8e55bf5` and `69d4c17c90` turned the rows over:

| the row the brief names | on main |
|---|---|
| `contain::reach_rows::a_shallow_crossings_containment_answers_one_way_or_refuses` | passes; refuses only for a reach the row states itself (`stretch()`); with the walk's bracket it asserts `OnEdge` |
| `planar_lane_carrier_rows::an_arc_crossing_a_face_on_its_trim_edge_refuses_within_its_reach` | gone; now `an_arc_crossing_a_face_on_its_trim_edge_is_split_there` |
| `face_reading_rows::a_spline_crossing_within_its_reach_of_the_trim_refuses` | gone; now `a_spline_crossing_on_the_trim_reads_the_edge` |

- They pass at ε 1e-6, 1e-9 and 1e-12. So the aligned pair "How wide the class is" describes is split where the arc meets the edge today, and the brief's before-and-after body has no refusal to start from.
- SPLICE's joined-end rows still pin a refusal, and not this one: `RUN_PAST_THE_BOUNDARY`, a boundary meeting on the run that is found and has no way to be placed. `work/splice/a-joined-runs-boundary-meeting-is-not-read-as-its-event.md` holds that as an open design question (`design: true`).

**What still differs from the ruling.** #8145's example (sine 1e-3, the curve 0.5ε over the edge, the root 500ε inside it) reads `In` on a plane face, for a line and a straight cubic, at `f64` and `Interval`. The ruling reads it on the edge. From 1.5ε to 9ε over the edge main also reads `In`, where the ruling refuses.

**The callers.** `placed_within_reach` still has two: `face_crossings` and `reduce`'s `meeting_on_rim`. The second already stands behind the boundary pass: `reduce::spline_face` calls `spline_interior` only where `read_boundary` answers `Clear`. What is left there is the reach.

**The boundary pass from `face_crossings`.**
- It is reachable with no new type: `face_boundary::face_boundary(y, face)` and `FaceBoundary::located(span, band)`. `face_crossings` does not walk the boundary for a strict crossing today; `joined_on_face` does, through the stretch reading.
- Cost per boundary edge, unoptimised build, `f64` medians: a line 35 to 60 µs, a circle about 75 µs, an ellipse 270 to 480 µs, a spline 0.5 to 2 ms.
- An unread member's window on a spline is the whole span (the edge's cover ball is long), so "near the crossing" cannot be read off the window. On a line it is local.

**`curve_pair::meet` is not ready to be the one reading.**
- **At `Interval` a straight cubic against a line edge refuses `Exhausted`** at every sine from 0.7 to 1e-3, 0 and 0.5ε apart, where `f64` meets. A bent cubic meets. Filed as `work/cpair/a-straight-spline-against-a-line-exhausts-the-walk-at-interval.md`. Put ahead of the point reading as the brief asks, it turns a landing that reads `OnEdge` at `Interval` today into a refusal.
- **Nearly parallel to the edge, at `f64`:** 0.5ε apart, a straight cubic escalates at 1e-3 and 1e-4 rad off the edge, where a line meets. A cubic bent by 2% escalates at 0.03 rad and meets at the others tried. With no gap all of them meet.

**The refusal zone, counted.** Every strict crossing the face reading stored, read again by the boundary pass. "Unread" is any boundary edge the pass could not read, wherever it stands on the span, so it bounds the zone from above:

| suite | ε | strict crossings | unread | of those, answered today |
|---|---|---|---|---|
| `topo --lib`, `ci` profile | 1e-9 | 309 | 1 | 0 |
| `topo --lib`, `ci` profile | 1e-12 | 309 | 1 | 0 |
| `sweep`, `ci` profile | 1e-9 | 9509 | 5 | 4 |
| `sweep`, `ci` profile | 1e-12 | 9678 | 9 | 8 |
| `demos/tour`, part (stopped at 480 s) | 1e-9 | 731 | 0 | 0 |
| `demos/tour`, part (stopped at 480 s) | 1e-12 | 731 | 0 | 0 |

- **Two rows would newly refuse**, both in `sweep`'s `two_rods_one_tilted_union`: `a_rod_turned_1e_6_about_x_unions_or_refuses_typed` (both ε) and `a_rod_turned_1e_8_about_x_unions_or_refuses_typed` (1e-12). Each has four circle × plane crossings that read `OnEdge` today and whose edge `meet` refuses (`Unsettled::Meter`, `curve_pair_pose_basin`). It is that meter, not the ε to Kε zone.
- The other two refuse today: `topo` `arc_end_rows::a_root_beside_an_arc_end_in_the_bands_own_parting_escalates` (both ε) and `sweep` `crossing_equal_rods::a_rim_in_the_gap_off_the_bisector_plane_escalates` (both ε).
- **The one row whose answer would move:** `a_spline_crossing_on_the_trim_reads_the_edge`, its crossing two escalations inside the edge at sine 1e-2. The curve passes 0.2ε over the edge, so its `In` becomes `OnEdge`.
- Not counted: `demos/wild`, the slow sets, ε 1e-6, and the rest of `demos/tour` (its gallery, `eps_regression` and the whole-study drive among it). The exact oracle was not run either.

**To settle before the unit is dispatched again.**
1. Where `meet` cannot read a member and the crossing's own point reads on that member, does the point answer? The point is within the band of the edge, which is what the ruling asks. If it does, the rod crossings and the `Interval` landings keep their answers. If not, `cpair`'s row is a blocker.
2. Whether `joined_on_face` belongs to this unit, while SPLICE's row on the same event is an open design question.

### Built (PR 9799, 2026-12-22)

- `boolean::face_reading::trim_side` asks a strict crossing's side of the curve against the trim, in the ruling's order: the crossing's own point where it reads on a member; the boundary pass's meeting near the crossing; the point's side where the pass shows the curve apart; else a typed refusal.
- "Near the crossing" is `curve_face::Stored::near`: each way from the crossing to a point of the curve decided past twice the escalation from the surface. Nothing in it is computed from the crossing's sine.
- Where the pass runs out of budget on a member (`work/cpair/a-straight-spline-against-a-line-exhausts-the-walk-at-interval.md`), a point of the curve that itself reads on the member still answers.
- `placed_within_reach` and `meeting_on_rim` had no reader left and are deleted. `spline_interior` stands behind a boundary pass that already read the whole edge clear, so it reads each meeting at its own point.
- `face_reading::joined_on_face` is not changed; it is `work/splice/a-joined-runs-boundary-meeting-is-not-read-as-its-event.md`'s.
- The counts, the cost and the exact oracle's readings are in the PR.

## Closed by PR 9799 (2026-12-23)

A strict crossing's side is asked of its curve against the trim edge. A place where the curve meets the trim is the crossing's own only where the curve is certified to stay on the surface between the two. The certificate is `curve_face::Stored::until`, and it replaces the use of `Stored::near` described above, which only says which part of the curve to read. Through the public Boolean at ε 1e-9, against main: of 504 solids that cross a brick's face beside its edge, none that main builds is lost, and 168 that it refuses now build.

What is left has rows of its own:

- `a-sound-operand-reads-as-invalid-where-a-spline-edges-joined-run-crosses-the-trim`: 60 of those solids still refuse, and the refusal blames a sound operand.
- `a-spline-faces-boundary-meeting-is-split-with-a-zero-tangent-at-a-dual-over-interval` (P1): the split parameter's lost tangent, where the face is a spline.
- `a-crossing-of-a-spline-face-refuses-where-its-edge-meets-the-trim-again`, and `a-rational-splines-speed-bound-prunes-a-crossings-trim-members-uncertified`.
