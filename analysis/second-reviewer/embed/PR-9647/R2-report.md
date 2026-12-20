# Review of PR 9647 (`embed/section-edge-point` @ 44f4ac769d, base 3c66131e17) — reviewer lane, full review

**Verdict: NOT-MERGEABLE-AS-IS** — one MAJOR, narrow. The deck-row half (the PR's subject) held under every probe I built. The closed-form branch of `lapped` changes a caller the body says is unchanged.
Probe branch: `embed/lap-fix-review-d402ae` @ ae993f3622 (probes, mutant switches, recorders; not for merge). Line numbers below are `crates/topo/src/injective.rs` at the head.

## MAJOR

**M1. A closed conic read through its join or lens reads a lap member 1/32 turn away from where `params` places it. DEMONSTRATED. Class: code + claim.**
- `through_of` (10001–10029) hands a closed, closed-form edge the span `(t0 − half, t0 + half)`, `2·CONIC_HALF_SPAN` = 1 + 1/32 turns. `present_curved_as` builds `Pieces::of(&chart, column, th.span, continued)` (10353–10354) with `continued = true` (10331).
- `Pieces::params` moves a member by `self.width` (the 1.03-turn span, 16597). `lapped`'s closed-form branch moves it by `self.span` (the chart's one turn, 10899–10902). Base used `width` for both. The body's "a closed form: t + n·span, as before" is false for this caller.
- Red probe: `probe_a_closed_form_read_through_its_join_reads_a_member_where_params_places_it` (unit circle, 64 vertex angles, both columns, pieces 0..3 a lap on): 480 of 512 members read off their params; in 20, `advance` is decided where the member's own parameters hold a turn.
- Reached by committed slow rows (recorder `LAP_WM`): 8,026 such reads in `a_sliver_whose_wall_closes_a_lens_at_one_vertex` (f64 and Interval) and `a_seamless_pipe_cut…::a_curved_rim_folded_on_itself_refuses_never_certified`; 684 give a different `advance` from the reading at `params`, 228 the opposite sign.
- What I could not show: a wrong verdict. Of 699 lap-carrying runs `monotone_run` accepted in those rows, the base reading agrees on every one; the rows' pass/fail is the same at head and under base emulation (`LAP_MUTANT=7`). I rate it MAJOR on the brief's bar (a rate sign wrong over a lap); on verdicts alone it would be a MINOR.
- No row in topo's or sweep's fast set reaches this path (0 of 382 lap reads), so the gate cannot see it.

## MINOR

- **m1. `Ends::of`'s sign is pinned by no row.** `k + n·wind` (mutant 5) survives topo's whole fast set (5,421) and injective's 709. My `probe_a_second_lap_crossing_the_first_is_two_runs` goes red on it (a run grown back through a join of wind 1). Test gap.
- **m2. The lap's deck shift is pinned by one unit assertion.** `lapped` ignoring n (mutant 2) reddens only row (a). No run-level row reads a moved image; the rows' deck is 0 on the other axis. Test gap.
- **m3. Only hand-made `General` nets go through `lapped` in the rows.** `Projected` (what the kernel makes for a spline ring) and `Fitted` are not read a lap on by any committed row. My projected-row probe passes. Test gap.
- **m4. No committed body reads a deck-row lap member.** Recorder: sweep's fast set reads no lap member at all; in topo's fast set plus injective's slow rows, the 82 deck-row reads are all in `lap_rows`. The ring is a scratch probe, not a row. The body discloses the missing body-level companion but files no row for it. Test gap, unscheduled.
- **m5. The stuck-pair row is stale against its own PR.** It names "unit 1 on this branch (the ring)" as the repair and says to re-ask once it lands; this PR lands it and its body says the three unions are unchanged. Its "means defect, not a design fork" rests on a straight angle it marks not measured. Doc/claim.

## NOTE

- `Pieces::width` is `t1 − t0` rounded to nearest, then treated as exact, so `params` is not a strict enclosure. Only `first.lo` and `last.hi` are ever read, so it is harmless.
- `reaches_end` as `laps ≤ 0` (mutant 4) survives everything, mine included: `stop` is set only where `th.stops`, never on a closed edge. Equivalent today.
- `params` to nearest (mutant 6) survives everything. Row (a)'s premise holds either way on this span.
- The cause stays in geom-brep: `net2_rate_box` over a one-ulp stretch is wider than over its superset. Any other reader that hands it a sliver still gets it.

## The claims

1. **`lapped` is `reduced`'s reading — held for deck rows; falsified for closed forms read through a corner (M1).**
   - Fuzz: 240 random closed nets, every deck in {−1,0,1}², 4 spans, laps ±1..3, 5 pieces, both columns: 28,800 readings. Each holds the row's own point moved by n end-displacements and its own point rate, and lies inside the reading through `reduced` at `params`. 12,526 rates are at least 1.5× tighter.
   - A deck is a translation by construction (`deck` reads the two ends' difference), so it moves no derivative. A framed non-harmonic row has no deck and reads the whole line, as before.
   - Sign: `next` gives `((k + wind, 0), +1)`, `prev` `((k − wind, 63), −1)`; the first piece a lap on holds the row's end and the last a lap back its start, on every trial.
2. **Every reader moved — held, with M1.** Left on `params`: `graph_read` 16934 (only under `through`), `monotone_run` 17749/17756/17772, `narrowed` 17845, `curve_onward` 14091 (never continued). All read `first.lo`/`last.hi` and a position through `reduced`. Rates still read at continued parameters: 16963 and 14122 (open edges only), `graph_beside` 18016 (a midpoint slope, any finite value sound) and `narrow` (harmonic only).
3. **Outward rounding — held, but it is not new.** Base's `t[i] + at(offset)` already rounded outward; that is the sliver. No rounded join-side end is ever read: a run from `runs` starts at laps 0 and grows at most one member per end.
4. **Nothing non-monotone read as one graph — held.**
   - Turn exactly at a smooth join, and 1e-15..1e-2 either side of it, ring span and (0,1), four column sets, four starting runs: never read across the join.
   - Two laps (deck (1,0), a lap overshooting a turn): at the crossing two runs' reaches meet and `apart` refuses; wide columns about the join refuse; narrow ones read one rising graph forward and grown back.
   - Lattice turn on the other axis: reach moves a turn; laps −2..2 correct.
   - These are presentation-level, where the curve is always Interval; I ran no body at Interval.
5. **A crossing never Embedded — could not tell.** I built no such body. Two carriers meet only on their section, which is the shared edge, so a pair read through a lap has nowhere else to cross; `graft_disjoint` gives share-nothing crossings, which never reach the lap reading. The only body I have that reads a deck lap is the ring, which is Uncertified at head.
6. **Pins — partly held.** Mutants on topo's fast set + injective's 709 (tilted-cap base reds excluded):
   - (d) `lapped` through `reduced` at the float offset: red on `lap_rows::a_member_a_lap_on_…`, `a_run_across_a_smooth_join_…`, `a_kink_at_the_join_…`; (c2) green. As the body says.
   - `lapped` ignoring n: red on `a_member_a_lap_on_…` only.
   - `next`'s sign flipped: red on `a_member_a_lap_on_…`, `a_run_across_a_smooth_join_…`, `presentation_rows::a_cell_beside_the_rim_is_not_read_past_an_edge_in_the_gap`, `presentation_rows::a_disks_rim_is_presented_at_its_join_and_its_turning_points`.
   - `reaches_end` laps ≤ 0, `Ends::of` k + n·wind, `params` to nearest: nothing red.
7. **No new refusal, nothing slower — held for what I ran.**
   - Topo fast set: base 5,417 run, head 5,421; the same 2 failures on both (`tilted_cap_rows::an_unanswered_side_reading_…` and `…::review_a_box_answering_on_another_aim_…`).
   - Sweep fast set: 3,055 pass on both.
   - Timing: `injective::` fast rows 2.3–2.8 s at three tolerances (703 rows), 14.4 s with the slow six (709); `lap_rows` 0.03 s. Topo fast set 27.4 s head, 27.3 s base. Sweep fast set 63–67 s on one binary under either behaviour.
   - Splits: the ring 2,170 → 2,243, verdict unchanged (563 s head, 555 s base). Nothing else measured; the slow rows on M1's path may have moved.
8. **Measured claims — reproduced.** With "deep" as any cell width under 1e-4: 141 pairs of 3v3/5v1, none Local; 120 offered no graph, 21 offered one that parts them; the plane parts none. Under mutant (d), which reproduces base's 2,170 splits, 121 such pairs, 81 with a Local face (the body's 63 I did not reproduce). **The graph gap is not this change's:** under (d), of 40 deep pairs with both faces presented, 24 are offered no graph. I did not trace why in `graphs_of`.
9. **Filings.** The stuck-pair table reproduces at head exactly (three verdicts, splits 0/2/1). P1/M fits `work/README.md` (verb breadth; more than a written fix). `work.py lint` passes. See m5. The ring row's "u-rate [−10.9, 19.9]" I did not re-measure.

## Style
Exercised: Q1 (prose and data sweeps of the touched area), Q3 (mutants), Q4 (sibling callers), Q5, Q6, Q7. Q2 without blame. Q8 not done: I read about 3,600 of 69,770 lines (500–620, 10300–11130, 14015–14125, 16525–17110, 17620–18120, 20300–20360, 20725–20936, 22600–22760, 63420–64070).

- 16595–16611, 10893–10907. Two spellings of a member a lap on: `params` (float, `Pieces::width`) and `lapped` (whole laps, `ChartCurve::span`). They agree only when the two widths do. This is the defect class the PR closes, minted again one branch over (M1). `sure`
- 10910–10939 against 10853–10859 and 10945–10960. `on_lap` repeats `raw`'s closure and `at`'s frame match; `rate_lap` repeats `derivative`. `on(t)` is `on_lap(t, 0)`, so the older pair is now a special case kept beside the general one. `sure`
- 17873 against 16609. A free `advance(p, t)` and `Pieces::advance(member)`. The free one is left for 11926 and two test rows; the docs at 11893, 13969 and 17691 still cite it for code that now calls the method. `sure`
- 16534–16538. `Run`'s doc says no reading of a member re-enters a lap by a rounding. `params` still does, for the position reads. `likely`
- 17776–17782. `reaches_end`'s doc still speaks of a parameter offset and "the offset test". `sure`
- 10887–10892. `lapped`'s doc states what it returns and argues nothing: not that the deck branch equals `reduced` less the neighbour slivers, not why dropping them is sound at a kink (each piece's own sign), and not what a lap is when the pieces' span is not the chart's. The argument lives in the PR body. `sure`
- 10899–10902. The closed-form branch needs no fix for the sliver (a closed form evaluates anywhere), yet it was rewritten, and that rewrite is M1. `likely`
- 63890–63894. `SPAN` is a measured constant from the ring's edge 10v1 with nothing re-taking it; a row that built its span from the fixture would follow the fixture. `unsure`
- 63896–63915 against 63685 and 63482. `closed_row` is a third builder of a 2-D net chart curve in the file's tests. `likely`
- 64030–64068 (c2). It asserts `monotone_run` is `None` on a run it has already found to hold a piece advancing the other way; it restates the sign loop. It did not go red under any of the six mutants. `likely`
- 63942–63951. Row (a)'s premise reads `params(&on).lo()`, a value no production reader reads (never a first member's). `likely`
- Class: where else a lap or period is formed from two different widths. I would look at `lens_runs`, `present_wall`'s continuation and `edge_piece`'s "moved by the whole turns"; not read.

## Spec deviations
- Reported by the author: no body-level true-crossing row. Not an improvement, and unscheduled (m4).
- Not reported: the closed-form lap changed for closed conics read through a join or lens (M1).

## Rubric
- Idiom and structure: 3. The integer lap is the right carrier; two widths and a duplicated read pair came with it.
- Test quality: 3. The rows go red on the real defect, but two of five planted mutants in the changed lines survive and no body reads the path.
- Doc and comment honesty: 3. "As before" is false for one caller; `lapped`'s doc carries no argument; one stale doc.

## Executed, as against read
- Executed (gate profile, f64 unless said): topo fast set at head and base; sweep fast set at head and base; `injective::` at 1e-9, 1e-12, 1e-6; the ring at head and base (clean builds) and again logged at head and under (d); the three unions at head; seven probes; six mutants plus base emulation as runtime switches (`LAP_MUTANT=1..7`) on one instrumented head build; the recorder over topo's and sweep's fast sets and 611 lens/join/seam rows of topo's slow set.
- In that slow selection five rows fail at head and under base emulation alike: `chord_join::torus_ring_rows` ×3 (on the author's list) and `review_cleave_nurbs_lane` ×2 ("the unminted M7-8 cube is not a finished body"; not on it, and not checked on a clean base build).
- Read only: the PR body, the three rows, `[topology.tiers]` "A side", `net2_rate_box`, `reduced`, `deck`, `through_of`, `graph_read`, `monotone_run`, `Ends`, `narrowed`, `graph_beside`, `curve_onward`, `graphs_of`'s head. Hosted CI not read. No PR comments exist.
- Not run: any slow set whole; any body at Interval; fmt, clippy, run-gates.
- Wall-clock: about 1 h 40 min.
