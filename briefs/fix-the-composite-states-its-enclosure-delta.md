# Fix list: PR 9147's delta pair (SCALAR, the ring composite states its enclosure)

Both delta reviews of frozen head `ad27299cd` are in, and both read **NOT-MERGEABLE-AS-IS**. Their rows are on `scalar/review-composite-r1` @ `4b13b5da89` and `scalar/review-composite-r2` @ `48fa2273a5`. Read them; the reviewers' isolation is over. Every item below is the orchestrator's ruling; the two reports follow verbatim.

**Your gate fixes at `082aeacac` are cleared: push them with this pass.** `lever_length` changes `L`, so every row below is read at the new head, not at `ad27299cd`. Merge `origin/main` in first (merge, never rebase). `docs/prompts/implementer-discipline.md` binds, foreground rule included: never arm waiters or background chains for your own builds or tests, and launch anything that outlives a 600 s call `setsid`-detached, then poll it in the foreground.

## Rulings

1. **R1 D1 (MAJOR, demonstrated): a shallow crossing near an end that reads ON becomes `Meeting::End`, and a face reading then drops its pierce silently. TAKEN.**
   - At a shallow pose the near-end arm may not answer `End` where the residual's change lies inside the span. Band-decided sides cannot show that the end's own zero holds the change, so the arm answers a joined meeting with its band bracket.
   - The reader then places it, `Pierce … In`, where the bracket decides the trim side. Where it does not, it refuses typed, naming the crossing. **Never `NoInterior` silently.** (The F1 build brief's item 5 stands: `decide_each` is `Stretch` on a shallow bracket. Say which offsets refuse and which place.)
   - **Rows:**
     - R1's `end_rule_rows::r1_a_joined_end_through_the_trim_keeps_its_pierce_wherever_the_part_stands`, at `y = 0, 1, 3, 10, 100, 400`: each reads the pierce or a typed refusal.
     - R1's dump: the `Joined → End` moves (20 fixtures at 1e-9, 45 at 1e-12) are undone, or each is justified against the exact oracle.
   - **The class: a row at the origin hides a pose-dependent path** (SPLICE's row stays green only because its brick sits at the origin). Give the end-rule rows an offset twin.
   - **R2's F5:** F1's row 1 (`admissible_candidates…`) sits within `5·10⁻⁷` of the box. Replace it with two rows, one clearly steep and one clearly shallow, and re-read what each answers after this ruling.

2. **R2 F1 (MAJOR, demonstrated), R1 D2 (MINOR, demonstrated), R2 S1 (the class): a shallow crossing within a knot's run is lost, or refuses `Touch` with a window that misses its root. TAKEN.**
   - **The contract:**
     - A transversal crossing at a knot is placed, whatever its pose.
     - Wherever a two-piece arm errs (the knot arm, the near-end arm, `open`, and every `?` inside them; the `Meter` arm too; at `Interval`, `prove` erring), the window it reports holds the whole run it read, both pieces, never `bounds` of one piece.
     - Sweep those arms and list each `?` with its disposition.
   - **Rows:** R2's `review_r2_rows::a_shallow_crossing_before_a_knot_is_found_or_held_in_a_window` and R1's `r1_red_a_knot_crossing_posed_shallow_is_placed` go green. Add one row where the arm's error is forced, showing that the window holds the root.

3. **R1 D3 (MINOR, demonstrated, a soundness miss): where `L` itself passes the box, a band bracket can miss the root, and the door admits it. TAKEN: such a crossing refuses.**
   - A sign decided past the band is the model's only where the numbers it is read on round within the headroom ("a run is admitted exactly where `R` is at least the box"). Where `L` passes the box (the stand-in for `R` until `Tol` threads), the composite refuses typed, with the pose's class, at `f64`. `Interval` already refuses there.
   - This retracts the F1 build brief's item 3, "one tier … including where `L` itself does", and item 6's "no third tier". The measurement shows the premise does not hold.
   - **Rows:** R1's 1000 km cylinder and sphere at ε 1e-12 and 2e-13 refuse at `f64`.

4. **R2 F2 (MAJOR, demonstrated): the three red gates. Fixed at `082aeacac`; push it.**
   - Say in the body what `lever_length` moved: which poses flipped, and on which rows.
   - Run the gates (`run-gates.sh`) before you push, as you did.

5. **R1 D4 and R2 F6 (MINOR/NOTE, mutants green): unpinned guarantees. TAKEN.**
   - **`lever_length` without its origin term.** Add a row that goes red: an offset part, which ruling 1's offset twin may already be.
   - **A shallow bracket's reach forced to zero.** Add an f64 assertion from below: the stated reach covers the bracket. A zero reach must red it.
   - **The door proving a band bracket's ends instead of deciding them.** R2 argues this is equivalent at `f64` (a decided sign implies a proved one). If no row at any scalar can tell the two apart, write the argument in the PR body as an equivalent mutant. Otherwise add the row.

6. **R2 F3 and R1 D7 (MINOR/NOTE, demonstrated): more refusals than the body lists. TAKEN; a refusal that moves is a behaviour change.**
   - In "What moved", list every refusal class the two reports measured that survives this pass:
     - the curved rational cubic × 1 km cylinder at sine 1e-5, a `Touch` window with margin −1.49e-9: trace its cause, which may be ruling 2's;
     - tori at small sine, `Meter{spline_composite_posed}`;
     - every crossing posed shallow past about the box from the origin.
   - Give one row for each class, and name who matches on each refusal (grep the matchers).
   - Restore the user-facing advice "steepen the crossing" (`topo` `boolean/mod.rs`) wherever a long shallow bracket again refuses `Reach`.

7. **R1 D5, R2 F4 and R2 S2 (MINOR, by inspection): prose F1 made false. TAKEN.**
   - Correct every site the two reports list: `cross.rs` (the `Each::Stretch` doc, the "two adjacent scalars" sentence), `roots.rs` (`Unsettled::Reach`), `face_reading.rs`, `store.rs`, `walk.rs`'s module header (name the pose), and `halved`'s and `BISECTIONS`' docs.
   - Make `lever_length`'s doc say exactly what the code reads.
   - Rewrite the PR body's "What a composite crossing hands its readers now", "What changed", "What moved" and "Rows and mutants" to the new head.
   - PR 9176 stacks on that text: tell me what changed in it, so I can pass it on.

8. **R1 D6 and R2 S3 (NOTE / style): `posed` and `slope_lever` read `SESSION_BOX_EXTENT` and `ADMISSION_FLOOR` as a site's own rounding count. TAKEN as scheduling.**
   - Make sure the P2 row that schedules `R` names both sites.
   - Correct the body's sentence that says `[ev]` 9181 asks the question: it does not.

9. **R1 style Q1 and R2 claim 3: the steep oracle. TAKEN.**
   - **Its `scale` is a second `L`** (no origin term, the torus major radius only, a floor of 1). The oracle reads the production `lever_length`, or an independently derived `L` at least as large.
   - **The constant 16.** Write its derivation in the oracle's doc. De Boor's rounding grows with degree (about `d·u·L`). If the bound depends on degree, carry the degree in the constant, and in the stated steep reach too if it is the same quantity. Otherwise say why 16 dominates up to the degree the kernel accepts. R2 measured to degree 28 with no counterexample.

10. **R1 style Q4: another program's row went stale.** `work/splice/a-joined-ends-run…` says the candidates are "a float step at `f64`, so the far-side argument is moot". F1 makes them `2Kε ÷ s` long. Add a dated section to that row saying so, with the numbers, as evidence. Do not close or re-band it.

11. **The tour's byte-identity was settled by neither review.** R1's release tour ran 31 minutes at this head without finishing.
    - Push this pass with a `[render]` commit, so `render.yml` renders the tour hosted. Read what moved, and say whether each move is right.
    - If the render's timing shows the tour slower at the new head than on main, report it with the numbers; it is a finding.

**After this pass:**
- The same pair re-reads rulings 1, 2, 3 and 5 at your new head.
- Push, report on the PR, and tell me by `send_message` with the head.
- Do not touch the P3 wording row the PR filed.

## R1's delta report, verbatim

# Delta review r1 — PR 9147 at `ad27299cd` (first frozen head `4c9c76dfd`, pre-F1 merge `716eb3b89`)

**Verdict: NOT-MERGEABLE-AS-IS.** F1 turns a shallow crossing whose span end reads ON into the end's own meeting, and a face reading then silently drops a pierce (D1). The fix pass itself is sound and the shallow brackets hold the model's root inside the box.

Rows, oracle, census and mutant results are on `scalar/review-composite-r1` @ `4b13b5da89`.

## Findings

**D1 — MAJOR, DEMONSTRATED. A crossing is lost, silently, wherever the part stands a metre from the origin.**
- Row `end_rule_rows::r1_a_joined_end_through_the_trim_keeps_its_pierce_wherever_the_part_stands` is `the_spline_count_reads_a_joined_end_through_the_trim`'s own cubic and brick, moved along the world's `y`. The model's crossing is the same place on the same face, `2K·ε` inside its edge.
  - At this head: `y = 0` reads `Pierce … In`; `y = 1, 3, 10, 100, 400` read `Ok((NoInterior, None))`. No refusal.
  - At the pre-F1 merge `716eb3b89`: every offset reads `Pierce … In` at the same parameter.
- Cause: `walk.rs:1045-1065`. Posed shallow, the near-end arm closes with band-decided sides; the start reads within the zero, so `closed` answers `Meter { BRACKET_BAND }` and the arm returns `Meeting::End(end)`. Its comment says the piece "holds none of the residual's change apart from the end"; here the change is 200 bands along, inside the span. Before F1 this was `OnSpan::Joined` with the root's own place, which `joined_on_face` walked through the trim.
- SPLICE's row stays green only because its brick sits at the origin, where the crossing is evidently posed steep.
- In my geom-brep dump the same move shows as `Joined → End`: 20 f64 fixtures at ε 1e-9 and 45 at 1e-12, with the exact root up to 30 bands inside the span and a stated reach of zero.
- The PR body's row 1 records this reading as ruled (`End(1.0)`); the ruling did not see its reader.

**D2 — MINOR, DEMONSTRATED. A crossing within the band's run of a knot, posed shallow, refuses `Touch`.**
- The knot arm hands `closed` the two pieces' runs (`walk.rs:330-345`), whose ends are by construction where the form first reads past the band. The residual decided there against the same band reads a hair inside the escalation (`9.95e-12` against `1e-11`; `9.9999999999948e-9` against `1e-8`).
- New refusals against the first head: 4 of 18 knot × plane fixtures at ε 1e-9 (slope 3e-3); 4 of 20 knot × 1 km cylinder at 1e-12, one at sine 0.3.
- Not in the body's "(a)" list nor in 9181's told list (trim edge, span end, other root). Red row: `r1_red_a_knot_crossing_posed_shallow_is_placed`.

**D3 — MINOR, DEMONSTRATED. A shallow bracket misses the exact root where `L` itself passes the rounding reach.**
- Cylinder and sphere of radius 1000 km (`L = 2·10⁶ m`), ε 1e-12 and 2e-13: four fixtures store a band bracket whose two ends read the same exact side, the root 1.5·10⁴ to 6·10⁵ bands outside. The door admits them. `Interval` refuses.
- No miss at `L ≤ 2·10⁵` at any ε, and none on in-box data.
- This is the third tier the build brief said not to build. 9181's sentence 1 as written ("past the reach … ends decided past the band") is not true there.

**D4 — MINOR, DEMONSTRATED (mutants green). Three F1 guarantees are unpinned.**
- The door proving, not band-deciding, a `Band` bracket's ends (`certify.rs:3089`): 391/391 green.
- `span_reach` without the surface origin's term (`walk.rs:855`): green.
- A shallow bracket's reach forced to zero: one row red, an `Interval` width pin. Every f64 row asserts the reach from above only (`enclosure_rows.rs:585`), so a zero reach on a bracket 7·10¹³ floats wide passes.

**D5 — MINOR, BY-INSPECTION. Present-tense prose F1 made false.**
- `cross.rs:110`, `cross.rs:670-672` (`Each::Stretch`: "at `f64`, a line's cell"), `cross.rs:733` ("at `f64` two adjacent scalars, or one"), `roots.rs:186`, `face_reading.rs:714`, `store.rs:19-26`, and `walk.rs`'s module header, which never names the pose.
- The fix pass removed "steepen the crossing" from the user's text (`topo boolean/mod.rs`); a long shallow bracket is again a cause of `Reach`.
- The PR body's "What a composite crossing hands its readers now" still says one float step and `Each::Every` at f64. PR 9176 stacks on that text.
- `span_reach`'s doc says "the span's" control points; the code reads the whole net's (`walk.rs:838-842`).

**D6 — NOTE, BY-INSPECTION. `slope_lever` is a site's own rounding count.** `ADMISSION_FLOOR · 2n · M · max|D| ÷ m` (`walk.rs:904-915`) counts the derivative's operations, read straight off `ADMISSION_FLOOR`. The body says the alternative "is `[ev]` PR 9181's question"; 9181's body and comments do not ask it.

**D7 — NOTE, DEMONSTRATED. More refuses than "(a)" lists.** On my kind × sine grid the slope's pose windows every torus crossing at sine ≤ 1e-4 (100×0.1) or ≤ 1e-5 (900×50) that the first head stored. Far from the origin, or on a 1 km surface, every crossing is shallow at any sine.

## Claims

1. **First-round findings fixed — held.**
   - F2: no door refusal remains in 937 fixtures × 4 ε; reading the outer f64 ends again reds the containment row.
   - F3: every steep bracket adjacent; 64 halvings red on `piece::the_sign_change_closes_to_adjacent_scalars` only.
   - F4: text corrected at Interval. F5: the sign-read mutant now reds `the_door_refuses_a_composite_bracket_with_no_sign_change`.
   - F7: the arm removed reds four rows. Items 6, 9–13 read and present.
   - F1: steep/shallow built; see claims 2, 3 and D1.
2. **Shallow bracket encloses the exact root — held in the box, falsified past it (D3).** Exact oracle, sines 1e-1 to 1e-8, near and 930 m from the origin, ε 1e-6, 1e-9, 1e-12 and 2e-13: about 1000 band brackets per ε, zero misses at `L ≤ 2·10⁵`.
3. **Steep majorant — held, measured.** About 180 steep crossings per ε (degrees 2–9, rational, to 550 m out): the worst miss is 0.69 of `u·L÷s`, against the bound's 16. No proof offered. Steep is decided on `L ÷` a lower bound of the sine, against the box.
4. **The pose — mostly held.**
   - `L` and `s`: as the sentence says, bar the doc slip in D5.
   - One reach through `rounding_reach`: **falsified as worded.** `posed` reads `SESSION_BOX_EXTENT` (disclosed, P2 row) and `slope_lever` reads `ADMISSION_FLOOR` (D6).
   - `ROUNDED`: sealed with `ScalarLanes`; the pose at Interval reds two rows.
   - Interval no worse: held. Against the first head, the only Interval changes are the F2 refusals gone.
   - DL1: zero bracket differences at `Dual64` on 937 fixtures × 4 ε.
5. **Moved rows — falsified by D1 for row 1's reading; the rest held or not settled.**
   - Rows 3–5 and the six-fixture row agree with my oracle.
   - `long_band_bracket_refuses_reach`: reproduced (cylinder and sphere 1 km at sine 1e-5 refuse `Reach`).
   - arc_held gap → straddle: read, not checked against an oracle.
   - "Nothing else moved": falsified (D2, D7).
   - Tour byte-identical: **not settled.** The release tour at this head ran 31 minutes (16 scenes, into the teapot) without finishing; I stopped it and the pre-F1 run.
6. **`own_place` never reads `End` on a `Joined` meeting — held.** `place_root` and `place_param` read one `end_rule` at one `t`, and `At` returns before a join. Every joined meeting of the dumps (36 at 1e-9) answered inside or window; no panic.
7. **Gates, prose, cost.** The tsv gate and `work.py lint` pass. Prose: D5. Cost: the new rows total under 0.5 s; fast set 9367/9368 (geom-brep, topo, geom-core), the one red my own row. Mutants per row: door sign read → `the_door_refuses…`; slope pose skipped → `a_slope_verdict_past_its_lever_is_a_window`; never shallow → `the_shallow_fixtures_hold_the_models_root`; always shallow → seven rows; band end left inside the band → seven rows; closing recorded proved → four rows; box ×10 and ÷10 → two rows each.

## Style
Exercised Q1, Q3, Q4, Q5, Q6; Q8 on `walk.rs`.
- **Q1, sure.** The steep oracle's `scale` (`enclosure_rows.rs:520-531`) is a second `L`: no origin term, torus major only, a floor of 1. It is not `span_reach`.
- **Q3, sure.** Reach assertions are upper bounds everywhere (D4).
- **Q4, sure.** `work/splice/a-joined-ends-run…`'s dated section says the candidates are "a float step at `f64`, so the far-side argument is moot"; F1 makes them `2Kε ÷ s` long.
- **Q5, likely.** A transversal knot crossing refused as `Touch` (D2) names the wrong thing.
- **Q6, sure.** The `End` reading of row 1 is disclosed as ruled, and owes more than a re-baseline (D1).
- **Q7, unsure.** I would keep a shallow root near an ON end as a joined meeting with its bracket.

## Executed
New-head build; probe at four ε with the exact oracle; first-head probe at three ε and the comparison; 15 mutants; the topo row at this head and at `716eb3b89`; fast set; composite rows at ε 1e-6 and 1e-12; gate and lint. Not executed: the tour comparison (started, stopped unfinished), python suite, the PR's full suites per ε, the stacked PRs, an oracle for arc_held.

## Deviations
- Box for `R` (disclosed, P2 row): sound, wider.
- No third tier (as briefed): D3.
- `End` for a shallow crossing at an ON end (disclosed as ruled): D1, not better than the brief.
- No glimpse of the other label's branch, `analysis/`, `scalar/orchestrator` or later comments. The fix brief I was told to read names two of the other label's row names and its branch commit; I read nothing of the branch.

## R2's delta report, verbatim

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
