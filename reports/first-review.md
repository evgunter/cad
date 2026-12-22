# Review: PR 9771 at 139dc4cb93b

**Verdict: APPROVE-WITH-FIXES.** Findings 1 and 2 are owed before merge. The core reading holds: an end ON is the end's meeting, gap ends are untouched, and one root lies on the run. What fails is the arc the meeting carries outward, on edges that flatten toward their end.

Red rows are on `scalar/review-recorded-end-a` (79d0df833).

## Findings

**1. MAJOR, DEMONSTRATED (red row, base refuses; `sure`). `past_the_end`'s fallback arc can miss the crossing it stands for.**
- Site: `composite/walk.rs` `past_the_end`, the `past_the_end_reach` return after the `CONTINUATIONS` loop.
- Cause: where the whole-width continuation is not proved monotone and the 1/16 and 1/256 ones do not reach the root, the outward arc is only Kε·sup/inf. The model's root is on the same polynomial and can be far beyond that.
- Walk level: polynomial edges of degree 3, 5 and 7 on a plane, end 0.5 or 0.95ε off, root 0.2 to 0.4 of the parameter past the end. In 74 of 80 cases the arc is short of the exact root. Example: degree 5, arc 0.115 m, root 0.300 m away. The base refuses all 80 as `Tangency`.
- Reader level: `topo::region::landings` lands with reach 0.0574 where the crossing is 0.150 away. A leg corner between the two reads "past" (`Ok(None)`) although the crossing is short of it. The base answers `Graze`. This breaks the contract of the existing row `no_end_read_crossing_carries_a_reach_short_of_the_exact_crossing`, whose fixtures are all straight.
- Not claimed: I built no whole body that comes out wrong. The crossing is off the edge's span.
- Rows: `flattening_end_rows::an_end_meetings_arc_holds_the_crossing_past_a_flattening_end`; `ruled_region_rows::an_end_on_a_flattening_edge_lands_with_a_reach_that_holds_its_crossing`.

**2. MAJOR, DEMONSTRATED (green mutant; `sure`). The new fallback arm is unpinned.**
- Setting that arm's whole arc to zero leaves all 718 rows of geom-brep `curve_face` + `curve_pair` (fuzz rows skipped) green, and the 34 topo end-window and ruled-region rows I ran.
- It is the arm that is wrong in finding 1, and the one that replaced the `Tangency` refusal.

**3. MINOR, DEMONSTRATED (red row, base answers; `sure`). `carrier_distance::departure` reads the end at a point.**
- `OnSpan::End(Start) => (t0, t0)` (`carrier_distance.rs:668`) starts the stretch at the end, although the meeting now carries a run. Before, the `Tangency` window started it past the run.
- For z = A(t+0.05)^5(1−t), with A = 200ε and 300ε, base answers `Above` and head refuses `InBand`.
- No wrong side is possible: every sample is decided off, and between the end and its root the edge is within ε. It is a new refusal, and "no meeting lies inside the stretch" is no longer literally true.
- The body lists this reader only for its window question. Row: `a_departure_from_an_end_read_on_is_read_past_its_run`.

**4. MINOR, DEMONSTRATED (`sure`). An end read ON is still decided by a chord or reach with the sine in it, in two arms.** Both are unchanged from base, and neither is filed as this defect.
- `near_end`'s opposite-sign arm decides `STRETCH` on `reach_to_end * speed`. On a cone the end rule reads no run, so nothing rescues it. At sines 1e-3 and 1e-4, stops up to 0.9ε before the root answer `End(Stop)`; stops 0.001 to 0.9ε after it refuse `Unsettled(Reach)`. The body's "placed like any other" is not enough there.
- The unproved-sign arm decides `STRETCH` on a chord. At `Interval`, the P1 row's own fixture (1 km cylinder, sine 1e-4, ε 1e-9) refuses `Tangency` at stops 0, 1e-5, 0.01, 0.5 and 30ε past the root, as at base. So the P1 row is answered at `f64` and duals only. The body calls the arm interval-only, but the item it cites covers only its missing row.

**5. MINOR, BY-INSPECTION (`sure`). The module doc states the retired rule.** `walk.rs:67-72` still says an end read ON is the end's meeting "only where the root of the end piece's polynomial continued past the end lies within the band … else a window". That contradicts `past_the_end`'s new doc in the same file.

**6. MINOR, DEMONSTRATED (green mutants; `sure`). Other parts of the arc are unpinned.** Green when dropped: the continuation's outward term, `past_the_end`'s inward term, and `near_end`'s zero arm's outward term. The first two were run on the reduced set (29 geom-brep and 34 topo rows). The third was also green on the 718.

**7. NOTE, DEMONSTRATED (`sure`). `past_the_end_reach` can now refuse an end that used to answer.** A cubic with a doubled last control point and `f` exactly zero at its start goes from `End(Start)` to `Unsettled(Reach)`, having no positive speed bound. By inspection, `certify`'s `nurbs_span_meter` refuses such an edge, so I expect no built body to reach it.

**8. NOTE, DEMONSTRATED (`likely`). An end ON within about a band of an interior knot still refuses** (`Tangency` or `Meter` windows), as at base. The sliver between end and knot is near at both ends. "Now it is always the end's meeting" is true of the arm, not of the walk.

## Claims

1. **Falsified** for the outward arc (finding 1). Held for straight carriers: 8,592 probes per scalar, no short arc at `f64`, `Interval` or dual. These covered plane, cylinder, sphere and torus; sines 1e-1 to 1e-5; both ends; with and without a knot by the crossing; ε 1e-9, 1e-12, 2e-13. I found no run holding two roots, and monotonicity excludes it.
2. **Partly falsified** (finding 4). In `past_the_end` and the zero arm, ON is the end's own distance or `f`'s proved zero.
3. **Held.** In the same census every moved answer had its end within 0.9ε. None of the ends at 1.5, 5, 9 or 30ε moved, at any scalar.
4. **Mostly held.**
   - `reach_of`, the landing's leg readings, the end rule, the storing door and `ends_agree`: sound given a sound arc.
   - `settle`'s crease check: sound. A run ends before its piece's far end, which reads past the band, so any crease is beyond it.
   - `landings`' gate: sound.
   - `departure`: finding 3.
5. **Held where I ran it.**
   - The `ruled_region_rows` far case is sound: a straight edge, so the continuation brackets the root.
   - The sweep `0.1ε` case builds, closed and at the closed-form volume, at ε 1e-9 and 1e-12.
   - topo spline-named lib tests at 1e-12: 319 pass on both trees, no verdict differs. Sweep: 27 tests pass on both.
   - These compare pass/fail of each tree's own pins, so they cannot see an unpinned move. The tour was not run.
6. **Falsified in part.**
   - The author's point mutant reds 2 geom-brep and 3 topo rows.
   - `past_the_end` with both arcs zero reds the same five.
   - The zero arm at a point reds only `an_end_read_on_is_its_meeting_with_an_arc_that_holds_the_crossing`.
   - Green mutants: findings 2 and 6.
7. **Held.** Both ask a different question, and neither holds a vertex record, so neither should call `ends_agree`.
8. **Not a defect of the same size.** `place_root` reads the chord first, then the run certified on the surface, which is C5's rule (PR 7887). The gap is where no run is read, a cone or a spline surface. The spline case is filed by this PR. I found no filing for the cone, from a title and keyword search only.
9. **Both deviations sound.** The zero arm belongs in scope: at base it gave no arc in 392 census cases. A temporary mutant is fine, but it hid finding 2, because one mutant at `end_meeting` cannot tell the arms apart.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8 (`walk.rs` end to end).

- **Q4/Q5, `sure`:** finding 5. Also `on_surface.rs:1230`, `reach_of`'s doc still says "none for … an end proved the root". The PR corrected that sentence in `cross.rs` and `walk.rs` but not here.
- **Q7, `likely`:** `Meeting::End`'s arc is now required, but `Bracket::End(T, Option<T>)` keeps `None` for a touch that is "never proposed". `settle` builds that bracket only to take it apart again. An invariant held by comment where a type would do.
- **Q2, `likely`:** the new comments in `departure` and `landings` spend several lines on why `ends_agree` is not called. That answers a tracker question, not one a reader of the code would have.
- **Q3, `likely`:** `a_refused_start_holds_the_crossing_inside_the_span` accepts a bracket, an arc or "within the band", and its name says "refused" while its mode is now "carried".
- **Q1, `unsure`:** `end_window_rows::end_arc` filters `Held::reach` to ends; a third spelling of "an end's arc" beside `Bracket::reach` and `Place::reach`.
- **Q6, `sure`:** the unproved-sign arm is disclosed but not scheduled as a DL5.2 case (finding 4).

## Executed

- Built head and base; ran the same probe file in both.
- Ten mutants through a temporary switch, since removed.
- topo spline-named lib tests at 1e-12, each capped at 120 s: 6 hit the cap on both trees. I stopped the `section_cert` and `pair_section` ones early as unrelated to the walk.
- Sweep tests at 1e-12, plus the `0.1ε` row at 1e-9. The `…wall_at_1e_12` cases I started hit my 200 s cap on head, so they are unsettled.

**Not run:** the tour (head or base); a full topo or sweep suite; topo at 1e-9, where I rely on hosted CI; a whole-body fixture for finding 1; clippy on my rows. Hosted `gate ok` was still queued when I looked.

## Deviations

- Disclosed: both sound (claim 9).
- Silent: the `departure` change (finding 3), the new `Reach` refusal (finding 7) and the `Interval` remainder of the P1 row (finding 4). Findings 3 and 4 owe a fix or a filed row; finding 7 owes a sentence.
