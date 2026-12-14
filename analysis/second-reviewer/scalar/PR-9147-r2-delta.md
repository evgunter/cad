# PR 9147, delta: R2's report, as delivered (2026-12-14T01:57:41Z, by send_message)

r2 delta report, PR 9147 @ ad27299cd (vs first head 4c9c76dfd). Rows: scalar/review-composite-r2 @ 48fa2273a5.

**Verdict: NOT-MERGEABLE-AS-IS**

The F1 band bracket holds the exact root everywhere I measured, and every first-round fix is in. Two things block the merge:
- The shallow path can lose a crossing silently at a knot: no meeting, and its root sits in no window.
- Three of the PR's own gates are red at this head.

## Findings

1. **MAJOR, DEMONSTRATED. A shallow crossing beside an interior knot is lost: no meeting, and no window holds its root.**
   - Fixture: a cubic B-spline with its knot at ½ (the piece before covers 0.1 of a straight line, the piece after 0.9), a sine of 1e-3 to a plane, and the root 0.2 zero band before the knot's point. ε is 1e-9, L ≈ 1.2 m, so L÷s ≈ 1200 and the crossing is shallow.
   - `cross` returns `Err(CrossRefusal{found: [], windows: [(0.49999996331721297, 1.0) Touch]})`. The root is at 0.49999975757566145, outside that window. The same happens at sine 1e-5, ε 1e-12. At 4c9c76dfd both were found.
   - Cause, by reading:
     - The knot arm (`walk.rs` ~334–345) closes on the `run` that spans both pieces. Shallow, `closed` decides the residual against the band at the run's ends, where the form just read past the band.
     - The residual lands in the gap, so `closed` returns `Escalated`.
     - `visit`'s error arm then windows `bounds = (piece.a, piece.b)`, the after piece alone.
   - Steep at Interval, the same arm can do the same through `prove` erring. Every `?` inside the knot arm is this class. The `Meter` arm would do it too.
   - Row: `review_r2_rows::a_shallow_crossing_before_a_knot_is_found_or_held_in_a_window`, red at ad27299cd.
2. **MAJOR, DEMONSTRATED (hosted CI on ad27299cd). Three gates are red, all from this PR.**
   - Slow set: `curve_face::rows::every_door_name_carries_a_listed_prefix` (rows.rs:581). The door-name census lacks `composite/walk.rs: BRACKET_BAND`. I reproduced it locally. The slow set's other red is main's `offer_rows`.
   - Lint `cover-kind-match.sh`: "RAISED arm walk.rs 0→5, ball 0→1". `span_reach` and the re-added `divisor`/`piece_divisor` read bounds outside the cover.
   - Lint `no-extra-real-bounds.sh`: `within_band.rs:517` `impl<T: Real + ScalarLanes> ScalarLanes for Sym<T>`. The PR added the `+ ScalarLanes`.
   - The body reports full runs green but says nothing about gates.
3. **MINOR, DEMONSTRATED. New f64 refusals that no row reaches, compared with 4c9c76dfd on 86 fixtures × 3 ε × {f64, Interval, Dual}.**
   - The knot crossings of finding 1. Two of them are sound: the root lies in the window.
   - A curved rational cubic × 1 km cylinder at sine 1e-5 (ε 1e-9): a `Touch` window over (0.1317, 0.6219), margin −1.49e-9. The root (0.417) is inside it. I did not trace the cause: a residual in the gap where the form read past the band.
   - Tori 100×0.1 at sine 1e-5 and 300×0.5 at sine 1e-6 (ε 1e-12): `Meter{spline_composite_posed}`, the slope pose's class.
   - Interval moved nowhere, and Dual64 equals f64 bit for bit everywhere.
4. **MINOR, BY-INSPECTION. The body and docs no longer say what is true.**
   - Readers' API: "At f64, `decide_each` … one or two scalars, wherever on the span" and "At f64 that is one float step". A shallow f64 crossing is `Stretch`, with a bracket up to 40% of the span (cyl 1 km, sine 1e-5: 2 mm).
   - "What changed": `within_the_band`, `piece_divisor` and the `Meters` threading are "gone". F1 brought all three back.
   - "What moved" still says `admissible_candidates…` reads `Inside`; F1 made it `End(1.0)`.
   - "Rows and mutants" still says "At f64: the bracket is adjacent".
   - `Unsettled::Reach`'s doc (roots.rs ~179–187): "At `f64` the bracket is a float step or a few". Fix 10's text, staled again by F1.
   - `long_band_bracket_refuses_reach` is the new f64 Reach source.
5. **NOTE, DEMONSTRATED. F1 row 1's move rests on a lever within 5·10⁻⁷ of the box.**
   - `admissible_candidates…` (line z = 1e-3(t − t*), L ≈ 1.0): L÷s ≈ 1000.0005 against a box of 1000. Any tightening of L or s, or R replacing the box, flips the row back to steep. The body presents it as principled.
6. **NOTE, DEMONSTRATED (mutants green).**
   - `span_reach` without its surface-origin term: no row reds.
   - The door proving a band bracket's ends instead of deciding them: no row reds. This is benign, since a decided sign implies a proved one at f64.

## Claims

1. **Held, with finding 4.**
   - My F3: a root at t*=1e-4 or 1e-6 now closes on adjacent floats.
   - F5: the door row is ported, and it reds when the door reads a steep bracket against the band.
   - Fixes 1, 3, 6, 7, 12 and 13 are in, by reading (`changes_sign` reads each end at `T`, apart; there is one `piece::sign_change` with `HALVINGS` = 1100; the SPLICE section is dated, kept open with its reason).
   - Fix 11: `Touch` still mints `Bracket::End`, but its only use is the crease's zero-arc `along`, which is acceptable.
   - Fixes 9 and 15: I took the body's word. My own uv tour run on the first-round lead was lost when this container was replaced.
2. **Held.** Every f64 `Band` bracket holds the exact root (rational de Boor on the model's data; exact residual signs at the ends). That is 62, 68 and 56 brackets at ε 1e-9, 1e-12 and 1e-6, at sines down to 1e-6 (cyl and sphere 1 km, torus 100×0.1, a plane 950 m out, curved rational, knot). I found no miss. Finding 1 is a loss, not a miss.
3. **Held empirically.**
   - 127 steep f64 crossings (planes, cylinders and spheres of 50–250 m, degree 3–28, up to 300 m out, rational weights and bent nets, sines 0.2–0.95): the worst miss is 1.7·u·L÷s_true, against 16.
   - By inspection, 16 is not a worst-case majorant for high degree: de Boor's error grows about like d·u·L. But s is a lower bound, and no counterexample exists in my set.
   - "Steep" is decided as 9181 says: `span_reach`·`root_lever` against the box.
4. **Held, with notes.**
   - `ROUNDED` is sealed (`lane_seal`): true for f64, Probe, and `Sym`/`Dual` over them; false for Interval.
   - No Interval reading moved. Dual equals f64.
   - The walk reads `SESSION_BOX_EXTENT` and `ADMISSION_FLOOR` itself (`posed`, `slope_lever`), not `rounding_reach`. That is the brief's interim, scheduled by the P2 row. See also the extra-bounds gate (finding 2).
5. **Partly falsified, by finding 3.**
   - Checked against the oracle: F1 row 1's `End(1.0)` holds (the end's residual is 2e-10 m, within the zero), and row 3's torus band bracket holds the root.
   - The tour's byte identity and the arc_held straddle were not re-measured.
6. **Held, by inspection.** `place_root` and `place_param` read the same deterministic end-rule chord at the same `t`. A meeting `cross` joins has no zero chord, and a chord-at-end root makes `several`.
7. **Falsified on gates (finding 2).**
   - The tsv registration is fine (enclosure_rows test oracle, 2 sites).
   - Cost: `a_crossings_bracket_encloses_the_models_root` takes 0.54 s in debug at 3 threads. I did not measure it on the gate's build.
   - Mutants:
     - posing at Interval: red, 2 rows;
     - never shallow: red, 3;
     - always shallow: red, 6;
     - no slope pose: red, 1;
     - the door reading a steep bracket against the band: red (the door row);
     - `span_reach` without its origin term: green;
     - the door proving a band bracket's ends: green.

## Style

Questions exercised: Q1, Q3, Q4, Q5, Q6.
- **S1** (Q4) Likely. The knot-arm error windowing the current piece only is a class: every `?` in a two-piece arm windows `bounds`. Sweep the near-end and `open` arms too.
- **S2** (Q5) Sure. `halved`'s doc and `BISECTIONS` describe only the shadow loops, yet `within_the_band` (now back, feeding `root_lever`) is one of them.
- **S3** (Q1) Likely. `posed` and `slope_lever` are a second spelling of `rounding_reach` (box over floor) until R arrives. The site states its own reach, though the doc names the swap.

## Executed
- Builds of the new head and of 4c9c76dfd.
- A probe of 86 fixtures at 3 ε × 3 scalars, plus 240 steep stress fixtures, with an independent Python-Fraction oracle.
- A store pass over every found crossing (211; the door refused none).
- 8 mutants. CI logs for ad27299cd.

Not done: the tour, the python suite, the arc_held census, a C1-knot `speed_hi` row. I read no other review branch, no analysis or orchestrator branch, and no 9147 comments.
