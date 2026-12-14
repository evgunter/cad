# PR 9147, delta: R1's report, as delivered (2026-12-14T02:37:54Z, by send_message)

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
