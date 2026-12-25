REVIEW OF PR 11219

Frozen head 4f954cdc, base fcd6b265. Rows are on `scalar/review-a-corner-on-record` at c988a89d (no trailers). `stands_on.rs` below is `crates/topo/src/census/stands_on.rs`; ε is 1e-9 unless said.

# Verdict: NOT-MERGEABLE-AS-IS

- The P0 is still open for some spline walls (finding 1). This is no regression, main says the same, but it is what the PR sets out to close. You say it is being mended.
- Two slow `step-import` rows are red at this head (finding 2). The lane's fast sets will not show them. The new answer there is right; the pins are stale.
- With those two fixed and finding 3 taken, I would approve. For every other kind of wall I found no bad body that comes back sound.

# Findings

**1. MAJOR, DEMONSTRATED, sure. A wall can go far below the plate beside its recorded corner and still be sound.** (Sent earlier.)
- Whole body: a prism whose rational rim (degree 9, weights 1, .05, …) goes 80.5 ε below the plate's top. It is `Ok` with the corners, with both, and with what the census asks for, on head and base, at ε 1e-9 and at 1e-6 (there 8.05e-5 m). With nothing on record: 4 findings.
- Cause A, `Heights::rise` (stands_on.rs:830) with `is_clear` (:693): the form read is h'·w² over the cell's first weight, but its coefficients are judged against the length band. Where the weights fall away, a large descent reads as Zero. Reading level: weights 1:.1 at −10 ε is refused; 1:.01 passes at −193 ε; 1:1e-4 passes at −16,258 ε.
- Cause B, `rises` (:662): each cell may fall by just under a zero, and nothing adds the cells up. Polynomial chart, weights all 1: 10/50/200/1000 cells pass at −7.0/−42.4/−175.5/−885.7 ε. Reading level only; I built no whole body for B.
- The doc above `rises` says the height is below nought "by less than the band" with the coefficient. That holds for the height test, not for the rise.
- Rows (red here): `stands_on_rows::a_dip_on_uneven_weights_is_no_clear` and `::a_descent_shared_among_cells_is_no_clear` at all three ε. In step-import, `a_rim_on_uneven_weights_that_dips_is_never_sound` is red at 1e-9 and green at 1.37e-12. It returns early at 1e-6, where its fixture's dip is no longer decided.

**2. MAJOR, DEMONSTRATED, sure. Two slow `step-import` rows are red at this head.**
- `tier_gate::every_corpus_import_passes_the_shared_gate` (tier_gate.rs:1399) and `wild::wild_refusals_are_typed_and_name_their_class` (wild.rs:840), both on `wild/foxtrot/abstract_pca.step`. It is pinned as refused ("is an unrecorded contact") and now imports.
- The new answer is right: a disc of radius 4 mm rests at z = 0 wholly inside a plate's outline. 2 solids, 9 faces, one face-pair record, volume 563.446 mm³ against OCCT's 563.446. Base refuses it with 4 verdicts.
- With that row set to `Pass(2, 2, 9, 15, 10)`, the tier_gate row passes at 1e-9, 1e-6 and 1.37e-12. `wild.rs`'s own list needs the same change. I left both to the fix pass; neither is on my branch.
- The rest of `step-import` is green at 1e-9: the fast set apart from my red row, and the other 95 of 97 slow rows.
- The importer tracker row `work/importgate/dm1s-touching-instances-refuse-at-the-aggregate-gate-unrecorded.md` is cited for this file, and the PR body does not mention the unlock.
- `editor-core` and `pncad` also pin refusals of this class. I did not run their slow rows; someone should before merge.

**3. MAJOR, DEMONSTRATED, sure. The two bar rows test nothing.** `lying()` (`a_touch_on_record_clears_no_more_of_its_wall.rs:57`) passes the frame's axis as its reference direction, so `sunk_bar` spans z .04 to 9 and `corner_and_tangent` spans z 0 to .9. Both are buried in the plate and refused for that.
- `a_second_touch_is_not_sound_for_the_corner_on_record` and the bar half of `a_wall_back_through_the_plate_is_never_sound` are therefore vacuous.
- With the frame corrected (my branch), both bodies are refused as meant, so the code is right. The bar then kills a mutant nothing else of the PR's killed (an edge below the plane passes).

**4. MINOR, DEMONSTRATED, likely. Most arms of `touches_as_recorded` are pinned by none of the rows I ran.** One mutant at a time, against the PR's non-spline rows, `stands_on_rows`, my bars and ball, and a topo subset (decided_meeting, standing, line_conic, backstop, cross_solid, deferral). The rest of the census rows could kill some.
- Survive: planar wall → true; crests of cylinder/cone, and of torus, skipped; `ruling_between` and `circle_between` skipped (also each with its crests); circle's far or near arc; an edge in the plane without a record; trough skipped, or `None` passing, or off its cover passing, or at an end without a record; a vertex on the plane without a record; `Sheet` zero; crest placement `None`; `answers_for` on an edge or a vertex always true; the spindle refusal.
- `one_way`'s four sides and four corners, one at a time: all survive `stands_on_rows`. All eight together survive the spline scene row.
- Spline scene row (~82 s): `inside_rises` → `Ok`, every chart end read as `End`, and rise allowed on creases survive it; skipping a spline edge's rise is killed. The crease mutants are killed by `a_touch_at_a_crease_or_a_joint_is_no_clear`.
- Skipping the sphere's crest is killed only by my new row `a_ball_that_dips_beside_its_corner_is_never_sound`; the body then passes `Ok`.
- Reason: a whole revolution has a seam meridian whose trough already catches every dip. Partial walls are what would pin the crest arms.

**5. MINOR, DEMONSTRATED, sure. One sound body is newly refused, and nothing can be recorded for it.** A ring resting on its lowest circle, where that circle is an edge: `Ok` on base with the corner; on head 3 findings remain and the census names nothing more to record. Recording the circle edge by hand is refused too (`ContactLane NotCertifiable`, "census builds no curve-touch lane"). Loud, and consistent with "touching is always recorded", but the body gives no recourse and the PR does not list it.

**6. MINOR, DEMONSTRATED, sure. `a_wall_that_dips_beside_its_foot_is_never_sound` is red at ε 1e-6.** Its 1e-5 dip fixture does not build there (`CarrierLineCircle` escalated, margin 1e-5 on a band of 1e-6). A test defect. The other non-spline rows pass at all three ε, with `lying` corrected. The spline and skinned rows I ran at 1e-9 only.

**7. NOTE, DEMONSTRATED, sure. The refusal does not say what is wrong.** The face pair is named, but every such pair reads "There is no way through yet for a designed contact; otherwise move the parts until their bounding boxes no longer overlap". Nothing says that the wall comes back or touches off the record, and separating the boxes is far more than is needed.

**8. NOTE, DEMONSTRATED, sure. How wide a strip passes as the corner's touch.** A bar whose underside has radius r leaves its corner tangentially and is `Ok` on both trees at r = 10, 100 and 1000. The strip within one zero is √(2rε), about 1.4 mm wide at r = 1000, along the full 1 m. Unchanged from main.

# Claims

1. **No silent sound body: falsified** by finding 1, for splines alone. Otherwise held: head never gave `Ok` to a dimpled apple with a skirt below, a ring dip of .02, a tip or foot then a torus dip or tangent, a cone on its ruling (5 seams) or tilted 5 mrad past, a second corner circle on the plate, or a bent tube with its low point at 0 or −1e-3. Base passed the first two and the second corner circle.
2. **Least-point argument: held** on those scenes and by reading. Finding 4 bounds what the rows prove of it.
3. **The band: falsified** for `rise` (finding 1); finding 8 for width. A cone rising .5 ε/m reads as a rest; 11 and 20 ε/m are refused by another gate; 50 ε/m clears arm 1 and is refused by arm 2. My 1–5 ε/m cones did not build.
4. **`rises`: the sign argument held.** 12,000 random nets, degree 1–5, half rational with weights .01–100: 3,413 cells clear, 0 wrong. The band inside it is what fails. By inspection, `sides_along` and the trim window's `End` look right.
5. **The record is the wall's own: held**, partly by inspection. `held_on` (census.rs:1887) takes seats from `confirmed` and not `area`, so a face confirmed by a line or point tangency also lends its edges. I found no unsound body from it. Stale records: not tried.
6. **No sound body newly refused: falsified** by finding 5 alone. Clear at head: cone and lemon on the tip, cup upside down, bell, cylinder and tangent flare r .001/.03/1/1.9, arch on two feet, filleted foot, tyre and wheel with tangent rounds, wedge on a corner line, round bar with its joint on the plate, cylinder on a rim point. Refused on both trees: half cylinder on its flat, round bar along an inner ruling, ring on an inner lowest circle.
7. **The findings:** finding 7. The decision logs were not compared: not settled.
8. **Time: no regression seen.** Skinned legs, 1/5/20: .3/1.1/4.1 s with nothing on record, .2/1.1/3.5 s recorded, so linear. The rational prism is about 55 s on both trees. The 50×50 net, 40 legs, and a wall a few ε clear: not run.
9. **`Interval`: held** on two bodies (finding counts equal f64's: round post 1, 0; dipping bar 7, 4). `Dual` cannot be asked, since `validate_pseudomanifold` does not take one. `Sym`: not run.
10. **Operations after a new record: held** on what I tried, below. PR 11106's own rows only as the lane ran them.
11. **The three answers: not settled.** `decided_meeting_rows::stands` is a weaker spelling than the rule (any seat on `f`, corners alone), but by reading, an error in it turns the row red, not green. The two bar poses I did not check against the bodies.

**The ops you suggested.** Round boss (r .5, height .8) on a 2×2×1 plate, recorded by the head with no finding.
- Cut by a box over part of the seat: intersect .16 and subtract 4.468318531, 2 solids and 9 records each. Base refuses both (`VertexReadTwice`). A second intersect of the first gives .04; every volume equals the hand value.
- Boxes ending at the seat's plane: intersect and subtract right on both trees, and right again after a second intersect.
- The other cases refuse loudly: a box with a side through the boss (`EdgeInFace`), the unions (`ClassificationInvariant`, and at head `TouchesItself`), and a second intersect of the subtract. No wrong answer. A split along the seat was not tried.

## Style

Questions exercised: Q1, Q2, Q3, Q5, Q6. Q4, Q7 and Q8 not. **The ones that matter most: S1 and S2.**

**S1 (Q3), sure.** The PR's rows claim more than they pin. `lying` builds bodies other than the ones the rows are named for, and nothing asserts where they stand (finding 3). The class is a refusal row that is satisfied by any refusal. `never_sound` (:242) is that shape for every body handed to it.

**S2 (Q5), sure.** The module doc says "Every decision is the band's: a Zero is a height within `z`" (stands_on.rs, "The reading"). The coefficients that `rise` returns are not heights. The sentence covers exactly the case where the code is wrong, and the doc above `rises` repeats it.

**S3 (Q1), likely.** `chart_ends` (stands_on.rs:604) is a second reading of whether a chart is closed. `pcurves::ChartPeriods::of` (`pcurves/mint.rs`) already reads that from a surface and a band, and `spline_trim.rs:871` uses it. The two can disagree on one chart.

**S4 (Q1), likely.** `spline_trim::curve_cells` (:2193) is a third Bézier cutter beside `bezier_cells` (:531) and `bezier_pieces` (:2130), and repeats the insert-and-pair logic. It takes `Cell`, `Side` and `sides_along` from `census::stands_on`, which imports it back. So a general spline module names one arm of the census, and neither reads alone.

**S5 (Q1), unsure.** `cover::placement_in_face` (cover.rs:807) sits near the existing on-face readings used for crests, and `trough_along` (:779) near the cover's own conic range. I did not show that either pair can give different answers.

**S6 (Q2), sure.** `held_on`'s doc and `Held::seats` say a seat's edges lie in the plane. The code takes edges of any confirmed neighbour, tangencies included (claim 5). The reader is told a stronger fact than the code establishes.

**S7 (Q6), sure.** The PR body lists what it does not do, but not the ring on its circle edge (finding 5), nor the imported file it unlocks (finding 2). Both are changes of answer that a user would meet.

Arm 1's long comments ("Every deferral above", census.rs:14667): I found none of them made false by the change.

# What I executed

- `topo`'s `stands_on` rows at three ε: 8 pass, my 2 red.
- `step-import`: fast set and slow set at 1e-9 on head; tier_gate at three ε with the pin corrected.
- The PR's sweep rows, non-spline at three ε; about 40 scenes on both trees at 1e-9; about 35 mutants; brute force of `one_way`; two scalars; three leg counts; the ops above.
- My tree carried an environment switch for mutants and test doors, inert when unset. The `step-import` runs used that tree, not a pristine checkout.

Not executed: the lane's `topo` and `sweep` suites, any `editor-core` or `pncad` row, clippy, the doc gate, hosted CI. The corrected sweep file was built and run; its commit was not run again as one suite.

# Deviations

- **Disclosed:** a wall beside the face, the post half over an edge, and the dome and half torus left to arm 2. All acceptable, and the brief says so.
- **Silent:** finding 5 (acceptable if it gets a tracker row) and finding 2 (the behaviour is good; the red rows have to be mended).
- **Mine:** the message above quotes no analysis branch or other review, and I read none.
