Review: PR 10797, frozen head a5690341a9 (base 7531f6735d)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR, four MINOR, five NOTE. At `f64` and point `Interval`, every box and cover I compared has the same bits as at the base. The fast sets the author had not finished are green here: geom-brep 3942/3942, topo 6430/6430.

Rows: branch `scalar/review-owed-re-entries`, commit 28097af092, on the frozen head. Two of the three are red there on purpose (F1, F2); the third, a cylinder wall at a dual, is green.

## Findings

**F1. MINOR, DEMONSTRATED, sure. A restated view's two ends became constants at `Sym`.**
- `periodic_nurbs.rs` `restated` enters the asked ends through `NurbsCurve3::inserted`, which is `T::from_f64`. The base used `from_computed`, an opaque unknown.
- The asked numbers can move: `Curve3::clamped_net` (`geom/src/curves.rs:1967`) reads them off the value channel of `T` ends.
- Probe: a span `5.4 + p .. 5.7 + p`, re-valued at `p = 0.25`. The asked end gives 5.65. The view's ends give `None, None` at the base and `5.4, 5.7` at the head.
- Row: `a_restated_views_ends_are_no_constants_of_a_span_that_moves` (red).
- `inserted` is itself an owed `from_f64` site (`an-edges-parameter-ends-enter-a-carrier-piece-as-constants`), now `pub(super)`. So two of the four periodic marks moved under another row's mark. Neither that row nor the body says so, and the periodic row says "Nothing is left here".
- A view that needs no shift already had constant ends at the base.

**F2. MINOR, DEMONSTRATED, sure for the function, unsure that a body reaches it. A parameter that swings a straight channel gets a finite tangent that no side has.**
- `coefficient_span`, channel `0.3 + a·cos t + 2t` over `[0.1, 0.9]` at `a = 0`, `a' = 1`. The upper end's tangent is 1.0750; its one-sided slopes are 0.5416 and 1.0. The lower end's, 0.915, lies between its sides.
- Cause: `min` and `max` ties keep `self`, and `hi` passes through two ties.
- The base read NaN here, so this is a loud failure turned into a quiet wrong number.
- The PR's four-slot row asserts only that this slot `is_finite`, so it cannot see it. The doc says such a slot "reads the corner as `Real::abs` does", which it does not.
- Row: `a_swung_straight_channels_box_reads_a_slope_between_its_sides` (red).

**F3. MINOR, BY-INSPECTION, sure of the text, unsure of the reach. `cut_width`'s reason is false for a region of several parts.**
- `line_patch.rs:1388` says the width "only scales a sign that every positive width leaves as it is", and the body says only signs are read.
- `one_to_one` joins the boxes of all of a region's parts before it takes the determinants (`line_patch.rs:680-700`). With parts of different widths, the widths set the hull and can set the sign. `gradient_boxes`' own doc says this ("the one scale every part's gradients are read at").
- The code is right. The stated reason would license dropping the scale, and nothing would catch that: with `cut_width` returning 1, geom-brep's fast set and all 95 line-patch and spline-face rows stay green.

**F4. MINOR, DEMONSTRATED, sure. `closed_bound::centre` claims more than it does, and the body understates its change at `Interval`.**
- Its doc says every `t` is inside `[t_m − h, t_m + h]`. At `f64`, with the outward rounding gone, 6 of 100,000 drawn spans have an end outside; the base has 0.
- At `Interval` the body says "wider by an ulp". That holds for point ends only. For ends `[1.9, 2.1]` and `[9.8, 10.2]`, `h` was the point 4.15 and is now `[3.95, 4.15]`.
- The upper end is the same to an ulp, so certification does not change. A definite refusal could become an undecided one; I found no case.

**F5. NOTE, DEMONSTRATED. `reduced` answers silently where the count does not fit.** On `None` from `whole_turns` it returns the unreduced parameter, and the opening is read far outside its domain. At 2147483647 turns the base is right and the head returns an infinite distance. From 2147483648 on both are wrong, so the class is older; the new arm adds one count and a quiet fallback. `clamped_view` refuses there.

**F6. NOTE, DEMONSTRATED. A non-unit period costs more at `Interval` than the body says.** On a loop of period 0.7, clamped views that build fell from 114 to 100 of 400 (99 on the reversed loop), and the widest evaluation grew from 1.1e-13 to 7.5e-13. Period 1 is unchanged. I found no production caller of `PeriodicNurbs3::new` with another period.

**F7. NOTE, DEMONSTRATED. Below about 1e-162 the swing still has no tangent.** The choice reads `a == 0`, but the root is zero wherever `a²` underflows. At `a = 1e-170` the tangent is NaN or infinite, as at the base.

**F8. NOTE, DEMONSTRATED, older than the PR. `form_ceiling`'s half-width is pinned by no row.** With `half_width` halved, the fast set and the 91 ruling, ceiling and coverage rows, slow ones included, stay green.

**F9. NOTE, BY-INSPECTION, unsure. The sweep's "three have the defect" may be short.** `harmonic.rs:39` `harmonic_sup_scalar` is the same root over two zeros. `harmonic_sup` has an inner root that is zero for every circle, over a named sum, which is the blind spot the body names. I did not settle whether a dual that needs the tangent reaches either.

## Claims

1. **No derivative false: falsified in the corner of F2, held elsewhere that I ran.**
   - Torus: three elbows (one long, one with negative angles), all box ends and covers. 34 false tangents each at the base, 2 at the head. Those 2 are the cover along the ring's axis, which the PR files.
   - Cylinder wall: 48 false at the base, 0 at the head.
   - Periodic: the PR's row covers several turns, both directions, a view starting on a knot and a moving period. It is red under each of three mutants. It uses one step size; I did not add a second.
   - Stated frame: by inspection, a dual gets `None` before and after. `own_interval`'s row is red with the old line back.
2. **"Does not move" doors: falsified by F1.** The others hold by reading: `read_about` cancels, `half_width` and `cut_width` are `f64` cell structure, and both readers of a whole-turn window hold every angle from any start.
3. **`f64` verdicts: held.** The digests of 246 box and cover numbers over four bodies agree with the base, at `f64` and point `Interval`. Periodic points, knots and nets agree at periods 1 and 0.25 and differ at 0.7, 3.3 and 7.1, as disclosed.
4. **`Interval` and `Sym`: held for verdicts in what ran; F1, F4 and F6 are the exceptions to the text.**
5. **Zero swing: held for values on both sides of the test**, `-0.0` and an enclosure `[0, 1e-300]` included. F2 and F7 are about tangents.
6. **`Real::stated_frame`: held.** Only `Interval` answers, and `f64`, `Sym`, the duals and the probe scalar take the default. It is the old walk's arithmetic, less the walk's debug assertion that a whole frame names a rotation. See S1 on whether it earns a door.
7. **Marks: held except F1.** I count 164 owed marks before and 142 after, so 22. `work.py lint` and both gates pass. The four finished rows are still `open`, as the body says.
8. **Rows would have caught it: partly.** Red: root put back, `own_interval`, view ends, view shift, `reduced`, sphere count. Green, so unpinned: `cut_width`, `half_width`, the summation's rounding pad set to zero, `read_about` moved off the middle, the unit weight entered as an unknown, and `whole`'s high end.

**The author's three doubts**
- *Is a half-width a place?* Not itself: it is a length between two places. The use is sound, because the ceiling's bound holds for whichever cell was cut. For `cut_width` the reason needs rewriting (F3).
- *An ulp wider near the band?* Not measured at the band. For `form_ceiling`, the old half-width was rounded to nearest and could be too small, so the new one is the safer. For `closed_bound`, see F4.
- *`squared_as_stated` as refitted?* Right. Origin, columns and repair are what the walk stored, and at `Interval` the keep stores columns as given.

## Style

Questions exercised: Q1 to Q8. **S1 and S2 matter most.**

- **S1 (Q1, likely).** `Real::stated_frame` and `Real::square_frame` have one signature, one meaning and one main caller, which tries them in turn (`rigid_motion.rs:1735-1741`). The trait now has two doors for "the frame these directions square to". The second exists so that a `from_f64` stands at a concrete scalar.
- **S2 (Q4, sure).** `closed_form_span_box` existed for callers with no span location. It now has the same `SpanLocate` bound as `chart_box`, so that reason is gone and it is a second door to the same boxes.
- **S3 (Q1, sure).** `coefficient_span` spells `√(a² + b²)`, which `harmonic_sup_scalar` is the home of. The zero-swing fix went into the copy.
- **S4 (Q4, sure).** The module doc of `basis.rs` (line 5) still says "the vector's `f64` values lifted", as do a row's doc and its variable names. Nothing is lifted there now.
- **S5 (Q3, sure).** `is_finite` in the four-slot row passes for any wrong number (F2).
- **S6 (Q7, likely).** `TurnWindow::Whole` carries a high end that no reader uses: shortened by 1 rad, topo's fast set stays green. The variant could hold its start alone.
- **S7 (Q7, unsure).** `restated`'s `motion` (a value less its own number) is a tangent extractor written as arithmetic. It took me longest to read, and F1 sits inside it.
- **S8 (Q2, likely).** `entered`'s doc has one line far longer than its neighbours after the edit.

## Executed

- `cargo nextest`: geom and geom-core whole, slow set included. 2561 of 2563 passed. One failed, `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`, at `boolean/join.rs:2091`, a file the PR does not touch; I did not run it at the base. I stopped the last, an `m10_10_r2_probes` row, after 584 s.
- geom-brep and topo fast sets: all pass. These ran with my probe tests added, and topo also with mutant switches compiled in and off.
- editor-core parity and `revalue`: 22 of 24 pass, same switches. The two reds, `revalue_boss_union_apart_to_its_parting` and `revalue_plate_param_apart_to_its_parting`, fail at the base with the same counts, (3014, 2205) and (4471, 5425).
- Base-against-head probes for periodic curves, `Sym` ends, `centre`, `coefficient_span` and four bodies. Twelve mutants.

**Not run:** the doc gate, workspace clippy, the full gate script, both demos (no demo, tool or bench names a changed function), other ε values, and the slow sets of geom-brep, topo and sweep beyond the rows named.

## Deviations

- The three functions that lost their type parameter: better than the brief. The rewritten `Dual64` half of the bit-identity row is a stronger check than comparing two spellings.
- `stated_frame`: acceptable, see S1.
- `skin.rs` and `mint.rs` left as they were: each reason is on its row.
- The cover along the axis: filed with its evidence, but with no priority or cost.
- Not disclosed: the reuse of `inserted` (F1), and the `Interval` widening of F4 and F6.
