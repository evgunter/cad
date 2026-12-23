# Review: PR 10129 at `9f2217b60cecea9e2c202e811bd4d5e2f2aad4b1` (every stored meeting keeps its tangent)

## Verdict: APPROVE-WITH-FIXES

The tangents are right everywhere I could make `meet` answer: 412 shallow gap-apart crossings, 208 contact readings and 336 grazing meetings, each against an independent solve or closed form. No MAJOR. The fixes are rows that pin who is marked `Unread`, two doc sentences, and one unexplained double door.

My rows are on `scalar/review-meeting-tangents` (commit `7debf4afc`, on the frozen head, no trailer): `crates/geom-brep/src/curve_pair/tangent/review_rows.rs`.

## Findings

1. **MINOR, DEMONSTRATED (mutants stay green): the `Unread` marking is unpinned at every site that gives it.** Three mutants each leave all 106 rows green (`tangent::rows`, `plane_touch_rows`, `curve_pair::meet_rows`, `curve_pair::walk`):
   - `pose.rs:2986` `crossed_beside` always `Root::Crossing` (a reflected harmonic root);
   - `walk.rs:1192` the walk's offered candidate marked `Root::Crossing`;
   - `pose.rs:1897` the two roots about a slanted touch marked `Root::Crossing`.
   The rows that exercise `Unread` hand the root in themselves (`tangent/rows.rs:414` `as_root!`, and `:489`), so they pin the selection and not who gets it. I could not reach the slanted arm through `meet` either: 120 poses of a line within the band of a circle's top, slanted, all refused or read a flat contact. `sure`.
2. **MINOR, DEMONSTRATED (mutant stays green): the meeting point's tangent is unpinned in `geom-brep`.** With `tangent.rs:109-113` returning the point as found, the same 106 rows stay green; the PR's rows compare the point's value only (`tangent/rows.rs:268`). Not run against the `topo` and `sweep` rows. `sure` for `geom-brep`.
3. **MINOR, BY-INSPECTION: the module doc names the wrong guard for a polished crossing's divisor.** `tangent.rs:22-24` says `curve_pair_pose_move` holds it off zero. `polish::bound` returns `Some(undecided())` where the move is not proved (`polish.rs:258-261`), and `Polish::closest` still hands out `Root::Crossing` (`pose.rs:1506-1522`), which `read_with` offers with a floor of −∞ (`curve_pair.rs:825-857`). On that path only the basin (`curve_pair_pose_basin`) was proved. By my derivation the basin is enough (sine² > 4·K·e, past K times any gap in the band), and no probe found a divisor at or below zero, so the code holds and the sentence does not. `likely`.
4. **MINOR, DEMONSTRATED (measured): on the trim side the tangent is read twice, and the PR does not say why both stay.** `face_reading::on_the_trim` takes the boundary pass's meetings (`face_reading.rs:536-557`), which are `meet`'s and now carry the tangent, and sends them through `stored_at` again (`:611-619`). The two agree to an ulp at a gap-apart shallow crossing: −990.5893973603742 from `meet`, −990.5893973603744 from `stored_beside` (`review_probe_the_trim_door_beside_meets_tangent`). Only the `Span::beside` source (`face_reading.rs:566`) needs the door. The door also refuses at a touch where `meet` now gives the held touch's tangent, and that no touch reaches it is, by the PR body, "read from the code and not from a run". `sure` on the measurement.
5. **NOTE, BY-INSPECTION: the decision log does move at a dual.** `spline_face` no longer asks `curve_face_lift_slope`, the dual's one decision in `StoresCrossing::lifted` (`curve_face/store.rs:448-455`); the deleted row matched an escalation on that predicate at `DualInterval`. Base scalars are unmoved (`lifted` is the identity there). The PR body does not mention it. It brings the dual's log towards the base's. `likely`.
6. **NOTE, BY-INSPECTION: the foot beside an end is a Gauss–Newton step.** `beside_a_point` (`tangent.rs:117-123`) leaves out `(q − p)·a″` in its divisor, the same kind of term the crossing gained. The error is gap times curvature, relative (about 1e-9), with no sine under it, so at `Dual<Interval>` the enclosure misses the exact foot's slope by that much. The module doc says only "solves the foot's". `likely`.
7. **NOTE, BY-INSPECTION: "the tangent is then the whole line" is not always so** (`tangent.rs:46-48`). `apart = past.min(det)` also straddles where the sine straddles the turning threshold with the divisor strictly positive; the result is then the hull of poison and a finite crossing tangent. Not run. `unsure`.
8. **NOTE, BY-INSPECTION: the selection's window is narrower than where a touch's pair can stand.** `angle_past_turning` (`walk.rs:523-534`) reads the turn within the escalation `e` of the pair. A pair within the band's zero of a touch can sit √(2z/Δκ) from it (4.5e-5 at Δκ = 1), where the sine is Δκ·δ, far past `2Ke`, and the full divisor is 1.5·Δκ²δ², positive. Such a pair would be read as a crossing with a slope near 1/(Δκ·δ). I found no route that offers one: the polish converges onto the touch and spline touches refuse. `unsure`.
9. **NOTE, DEMONSTRATED (red at head and at base): `topo boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn` fails** at `offer_rows.rs:2027` (`transverse_frame_reach_past_tangency`, "Pass" where a march refusal is wanted). It fails with the same message with `crates/` checked out at `a128cda`, so it is not this PR's. `sure`.

## Claims

| # | Result | Evidence |
|---|---|---|
| 1 | Values: held. Log: moves at duals | PR's bit-for-bit rows pass; 5 parity documents pass. Finding 5. `spline_face` stores `curve.carrier().eval(t)` (`reduce.rs:4295`). The selection's curvature read has no decision in it (`geom/src/carrier_speed.rs`, read). |
| 2 | Held | I checked the Jacobian and both step components by hand against `tangent.rs:128-139`. 412 answered poses (circle r = 0.1, 1, 10 and a parabola; sines 0.5 down to 6e-5; gaps 0, ±5e-10, ±9.5e-10; four ways of moving) against a central difference of the closest pair solved at 60 digits: worst relative error 4e-16 at `Dual<f64>`, same with operands swapped. Every `Dual<Interval>` enclosure holds the truth (width up to 1.6e-6 relative). Shallower poses refuse. Divisor: finding 3. |
| 3 | Held | 13 poses × both senses of each curve × both orders × both duals, all on the closed form: circles outside (r = 3, 1, 1e-3) and inside (0.5, 0.999, 0.999999, 1.001, 3), line and circle (sliding, turning), line and ellipse, an ellipse and its mirror image, a circle on an ellipse. The contact's step is unchanged by the sign of `n` (algebra). The touch beside crossings I ran only as the PR's row. |
| 4 | Held on what answered | Line and circle grazing in a plane and a gap over it (r = 1, 1e3, 1e5; depth 1e-8 to 1e-4): 320 meetings, worst 9e-6 relative at r = 1e5, which is the value's own conditioning. Ellipse and circle subdivision roots to depth 1e-7: worst 2e-9, intervals hold. Below those depths everything refused. I found no `Crossing` that is a touch. |
| 5 | Not settled | Finding 8 is by derivation. A spline with a curvature jump beside the window and the `Dual<Interval>` threshold were not run; a row calling `tangent::meeting` with `Root::Unread` on a creased spline, and a bisection on the angle at `Dual<Interval>`, would settle it. |
| 6 | Partly | By inspection the foot has no sine under it, so an end that touches is fine; standing off costs finding 6. End candidates are offered first and kept by the ring, which is the foot's tangent at fixed topology. Nothing beyond the PR's row was run. |
| 7 | Held on what ran | The PR's rows pass. In my probes a line 5e-10 above a circle's top reads (0, 0) and (0, 1) at both duals; no huge number or refusal at any touch `meet` answered. The first row's tables I ran only as the PR's rows. |
| 8 | Not settled | Only the PR's `a_tangent_that_is_not_real_moves_no_value` (passes). `finish` and `stretches` sort and decide on values, by reading. "The whole line" at `Dual<Interval>` was not followed. |
| 9 | Partly | The five storing sites are as listed (`carrier_cross.rs:150`, `reduce.rs:2437`, `slit.rs:3833`, `reduce.rs:4293`, `face_reading.rs:537`). I did not follow `census/curved.rs:694` (`Interior`) or `ring_path.rs:2124` to confirm they store nothing. |
| 10 | Reader exists; done twice | `face_reading.rs:615` is the one caller. Finding 4. |
| 11 | Four red, four green | Red as named: contact read as crossing (5 rows), selection dropped (2), second-order terms dropped (2), slopes given to the wrong curve (4). Green: findings 1 and 2. `topo` and `sweep` mutants not run. |
| 12 | Two sentences off | Findings 3 and 7. The named rows exist (`pose.rs:922`, `:936`, `polish.rs:44`); I did not check that `curve_pair_coplanar_sub_convex` is asked on the subdivided path beyond its mention at `pose.rs:342`. |
| 13 | Held where sampled | See below. |

## Style

Questions exercised: Q1, Q2, Q3, Q5, Q6, Q7. Q4 and Q8 only as far as the files above.

- **Q1, matters most.** `face_reading.rs:611-619` with `curve_face/store.rs:302-316` and `tangent.rs:128-139`: two derivations of one meeting's tangent, agreeing to an ulp where measured, each with its own behaviour at a touch (finding 4). Probably the class "a door kept beside the source that replaced it"; `stored_at`'s vertex arm is the other place to look. `sure`.
- **Q1.** `Polish`'s Gauss–Newton step and `tangent::crossing`'s full step are two spellings of the closest pair's equations, and `beside_a_point` is a third, without the second-order term (finding 6). `likely`.
- **Q2, matters.** `tangent.rs:22-37` holds each divisor off zero by naming a decision made elsewhere. Nothing ties a `Root` to the decision having been asked on that path, and finding 3 is one where it was not. `sure`.
- **Q2.** `tangent.rs:1-59`: about 58 lines of argument over about 100 of code. `sure`.
- **Q3, matters.** `tangent/rows.rs:283-286`: the operand-order assertion is `near || !real`, so it passes whenever a slope is not finite. `sure`.
- **Q3.** `tangent/rows.rs:414-446` and `:489`: the `Unread` rows construct the root, the premise that leaves out the failing case (finding 1). `sure`.
- **Q3.** The PR says `a_tangent_that_is_not_real_moves_no_value` has no mutant; by its own account it cannot go red from this change. `likely`.
- **Q5.** `curve_pair.rs:126-130`: `Meeting`'s doc says the point and both parameters carry the model's tangent, but `Root::Own` and an end-on-end meeting return as found (`tangent.rs:76-78`). Whether those are real at `Dual<Interval>` I did not check. `unsure`.
- **Q6.** Unscheduled deviations: a pre-pass vertex now keeps the edge's equation ("agree to the band" is not measured for the tangent); the few-ulp `Dual<Interval>` difference whose door was "not found"; a contact found by the walk "not done". None has a `work/` row of its own. `likely`.
- **Q7.** `tangent.rs:101`: the arm `Root::Own | Root::Crossing` can never see `Own`, which returned at `:76`. `sure`.
- **Q7.** `Root::Own` means both "an end with its foot" and "a witness of a shared run", and `Unread` is given at four sites for three reasons; the enum says how the tangent is read, not what was found. `unsure`.
- **Q7.** `StoresFoot::carried` (`geom/src/curves/one_foot.rs:867-882`) is a general "lift a solved value" on a trait named for feet, with one caller. `unsure`.

## What I executed

- Built the frozen head (`CARGO_TARGET_DIR=/home/user/review-target`) and a second tree for mutants.
- PR rows: `topo` `stored_meeting_rows` and `curved_lane_spline_rows`, 30 passed; `sweep` `a_parted_edge_keeps_its_tangent`, passed in 4.7 s; `geom-brep` `curve_pair | curve_face`, 791 passed; `topo` `boolean::`, 1021 of 1022 (finding 9).
- Parity: `the_lanes_record_alike_at_the_nominal_interval` for `boss_union`, `crossing_slots`, `die_pips`, `plate_param`, `kiss_carry` with `RUST_MIN_STACK=8388608`: 5 passed.
- My rows, both passing at the head: `review_a_contact_keeps_its_tangents_reversed_and_swapped`, `review_a_shallow_crossing_a_gap_apart_matches_an_independent_solve`. Four printing probes (`review_probe_*`) beside them; their numbers were compared outside the tree with mpmath at 50 to 60 digits.
- Eight mutants, one at a time, over the 106 rows named in finding 1.
- Finding 9 rerun alone at the head and with `crates/` at `a128cda`.

Not executed: the `geom` fast set (stopped at 203 passed, for time), the whole `topo` fast set outside `boolean::`, clippy (my rows included), `doc-gate.sh`, `run-gates.sh`, the `topo` and `sweep` mutants, the slow sets, and any comparison of decision logs against main.

## Deviations

- **A pre-pass vertex keeps the edge's equation** (disclosed): plausible, not measured for the tangent, owes a row or a `work/` file.
- **`Dual<Interval>` and `Interval` differ by a few ulps in a turned body** (disclosed): pointed at an existing row; acceptable.
- **No dual run of a contact found by the walk** (disclosed): owes a scheduled follow-up, since finding 1 shows the marking there is unpinned.
- **The dual's decision log loses `curve_face_lift_slope` on spline-face pierces** (silent, finding 5): better than before, but should be said.
- **The trim side keeps its door over meetings that already carry the tangent** (disclosed as "the same", reason not given, finding 4): owes the reason or a follow-up.
