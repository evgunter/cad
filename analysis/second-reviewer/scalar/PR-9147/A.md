report, PR 9147 @ 4c9c76dfd. Rows branch: scalar/review-composite-<own rows branch> @ <sha>.

# Review — PR 9147 `scalar/the-composite-states-its-enclosure` @ 4c9c76dfd (base 3220734c9)

**Verdict: APPROVE-WITH-FIXES**

The core claim holds under an independent exact oracle: at Interval, every composite crossing bracket holds the model's exact root, on 30 brackets over fixtures the PR does not name. 7 of 9 mutants go red. Main and head find the same crossings and windows on 180 fixtures × 3 scalars. Python is 1079/1079 on both trees, and the CI red is main's own. Two defects need fixing: the readers' API sentence "at f64 one or two scalars" is false near parameter zero (demonstrated), and no row pins the door's new composite sign read (mutant green). Rows for both are on `scalar/review-composite-<own rows branch>` @ <sha>.

## Findings

1. **MINOR, DEMONSTRATED. At f64 the bracket is not adjacent for a root near parameter 0, and `decide_each` answers `Each::Stretch`.**
   - `walk.rs` `sign_change` (≈l.735–777) halves exactly `BISECTIONS` = 64 times. It has no stop when the ends close on adjacent floats.
   - From a monotone piece `[0, W]`, 64 halvings leave the bracket W·2⁻⁶⁴ wide. That is adjacent only where t ≳ W·2⁻¹².
   - Unit segment on `[0,1]` crossing a plane at 53°:
     - t*=1e-3: 1 ulp, `Every(2)`;
     - t*=1e-4 (100 000 zero bands from the end): 4 ulps, `Stretch`;
     - t*=1e-6: 256 ulps, `Stretch`.
   - `face_reading.rs:762–805` `joined_on_face` then refuses `Reach` at f64.
   - The PR body's readers' API says "at f64 that is one float step (or zero at an exact zero)" and "at f64 one or two scalars". Both are false here, and the held row `a-legs-section-side…` would be specified on them. `enclosure_rows`' "adjacent" assertion only passes because every fixture crosses at t≈0.3.
   - Enclosure, the door and the reach (5e-20 m) stay sound. Only the f64 reading count and the sentence are wrong.
   - Fix by halving until `!(lo &lt; c &amp;&amp; c &lt; hi)` under a cap of about 1100, or by correcting the sentence.
   - Repro: `scalar/review-composite-<own rows branch>`, `composite::own_review_rows::a_crossing_near_parameter_zero_is_read_at_one_or_two_scalars_at_f64`. Red at head.
2. **MINOR, DEMONSTRATED (mutant green). The door's composite sign read is pinned by no row.**
   - Mutant: `certify.rs:3073` with `changes_sign("spline_composite_stored_root_bracket")?` removed. The geom-brep composite, store, end_rule and door-reach rows stay green: 107/107.
   - The only `Unbracketed` row (`store_rows.rs:785`) states a conic bracket.
   - Row added: `own_review_rows::the_door_refuses_a_composite_bracket_with_no_sign_change`. It is green at head, and red under the mutant (the door stores t=0.3000003 inside a bracket (0.3000001, 0.3000005) that holds no root).
3. **NOTE, DEMONSTRATED (mutant green, no fixture). Taking the smaller piece's `speed_hi` at a knot is not observable.**
   - Mutant: `walk.rs:301` `first.max(second)` → `min`. 107/107 green, and my oracle is unchanged.
   - I could not build a failing fixture:
     - a C0 knot (multiplicity = degree), where the speed jumps, is read as a crease (`Unsettled::Crease` window);
     - at a C1+ knot, both pieces' hull bounds cover the knot's own speed, and the bracket lies within about a band of the run.
   - `max` is right. I filed no row.
4. **NOTE, BY-INSPECTION. At Interval, `decide_each` is `Each::Stretch` for practically every composite crossing.**
   - Measured Interval brackets are 2e-6 to 1.2 bands wide: tens of ulps and up. `every_scalar` (`cross.rs:694`) gives up past 4 scalars, so a joined end's reading of a composite root refuses at Interval.
   - The PR body's "up to four at Interval, past which `Each::Stretch`" is literally true. The held row should know that `Stretch` is the normal Interval case, not the exception.
5. **NOTE. CI.** The hosted red is main's own. I ran `offer_rows::every_withdrawn_tolerance_stays_withdrawn` with `--ignore-default-filter` at base 3220734c9 and at head 4c9c76dfd. Both fail with an identical panic: `offer_rows.rs:2019`, "transverse_frame_reach_past_tangency: at 4.949999999999999e-10 the withdrawn offer meets MarchRefuses("limb 3 (uniqueness tube) is undecided"): Pass". That matches run 49084852593's log and GREEN's open row.

## Claims

1. **Held.**
   - My own oracle: the model's f64 data is dumped as bit patterns from a probe test, and Python `Fraction` does homogeneous de Boor (any degree, any knots) plus the residual's exact sign (plane, cylinder, sphere, torus by the S² − 4R²ρ² sign).
   - 80 fixtures I chose: steep (sin 1, 0.999; degree 3, 5, 7 on a plane and a torus tube; a 1 km cylinder normal to its wall), a rational cubic on a sphere, knot crossings (cubic with an interior knot, crossings at the knot and ±0.3/0.9 band from it, plane and torus 10×0.01), near-end scans (1 km cylinder, sine 1e-2 and 1e-3, span ends from −3 to +3 bands of the root, both ends), thin tori (1000×0.01, 100×0.001, 100×0.1 at sine 1e-4), and small-t and far-parameter spans.
   - Every crossing's Interval bracket (30 of them) has opposite exact signs at `lo.lo`/`hi.hi`.
   - f64's worst miss is 0.048 band (thin torus 1000×0.01), within the PR's 0.057.
   - Two Interval refusals (`Touch`, thin tori 1000×0.01 and 100×0.001) are refusals, not misses.
   - The knot path ran: plane knot δ=0.3 gives `speed_hi` 2.4, the after piece's sup and the larger of the two.
   - Mutants: the PR's narrow-by-one-band and move-by-one-band (M5, M6) are red (20 rows each, and my oracle shows 30/31 misses). Drop the right end's proof (M1): red (3 rows, 14 oracle misses). Drop the left end's proof: red. Hull the ends: red (the leaf row). `BISECTIONS` 40: red (4). `BISECTIONS` 16: red (29). The min-speed mutant and the door skip stay green: findings 3 and 2.
2. **Held: already what ratified text says.** DESIGN `[simple.conditioned]` makes every f64 value a real number with no rounding charged, and DL5.2 (README l.172 on) carves no exception. DL5.2's "enclosure … its search proved" at f64 is therefore the real-number reading, and the P3 wording row is the right vehicle. Nothing waits on Ev.
   - Practical half, BY-INSPECTION: no fixture can flip a definite answer. The miss is at most about 0.06 band, and `decide` separates Zero (≤ zero) from definite (&gt; escalate = 10·zero) by a 9-zero gap. A 0.06-band move can only turn OnEdge into an escalation refusal (or back) when the point sits within 0.06 band of the zero's edge. It never turns In into Outside or OnEdge into In.
3. **Held, with finding 2.**
   - `Bracket` has private fields, a private `end`, and `stated`/`stated_end` behind `#[cfg(test)]`. `Proposal::stated*`/`moved_to` sit in a `#[cfg(test)]` impl (`cross.rs:488`).
   - `crosses:false` is minted only by `Bracket::end` for `Meeting::End`/`Touch`, and Touch is never proposed. Skipping the sign read there is sound: the candidate is the end's own parameter and the bracket is `(t,t)`.
   - `OutsideBracket`/`Unbracketed` are unreachable from a walk-minted proposal: `t = mid_param(lo,hi)`, and the door re-reads the same residual at the same f64 (inclusion-monotone at Interval), with `eval_at` = `eval(at_place)`.
4. **Held.**
   - Main vs head on all 180 probe fixtures at f64, Interval and Dual64: identical root counts and window counts. That includes 50 boundary splits `[0,s]`/`[s,1]` with s within ±0.12 band of the root (1 km cylinder, sine 1e-3 and 1e-2).
   - Instrumented head: the `past_the_end`-via-`Meter` arm ran on 10 of them. Each resolved to `End` at the shared vertex, consistent with the exact root within the band of it. No crossing was dropped, and none was reported as two crossings: each span reports the shared vertex as its end.
5. **Held.** At Dual64, the bracket's lo, hi and t bits equal f64's on all 80 fixtures, and the window lists are equal. That covers the knot, near-end (including the middle-rounds-to-an-end and `Sign::Zero` exits) and small-t cases. Interval-only straddles are not taken by the dual.
6. **Held where checked.**
   - The arc row: the exact root is t=5/6 (1.2t²+0.8t=1.5), and the point is (1.5, 5/9). The brick's bottom edge is y = f64(5/9), so the root is about 1e-17 m from the edge: a split at (1.5, 0.556) is right.
   - Every moved row passes at head (440-test topo and geom-brep filter).
   - Python: I built `pncad-py` at head 4c9c76dfd and at base, and both run 1079 tests OK (2 skipped). Pinned answers do not move; unpinned answers were not compared.
   - Demos: not run (the orchestrator's).
   - Not independently re-oracled: `face_reading_rows`' In/OnEdge and SPLICE's three `end_rule_rows`. See style S4 on the OnEdge disjunction.
7. **Held, with findings 1 and 4.**
   - `speed_hi·(hi−lo)` bounds the arc: it is the piece's hull sup, or the max of two pieces covering a run that straddles the knot. At Interval it uses `.hi()` of the interval product.
   - `decide_every` is sound by the triangle inequality: |chord_c − chord_t| ≤ arc.
   - The removed joined-by-stretch arm: a root whose chord to the end is within the zero at t, but not chord + arc, used to read `Joined(end)` when `on` certified the run (plane, cylinder, sphere). It now refuses `PlaceWhy::Reach`. At f64 that needs chord within about 1e-16 m of the zero's edge, so it is practically never. At Interval it needs chord within up to about 1.2 band of the zero's edge.
8. **Held, with style S1–S3.**
   - No code or doc still names a removed item; the remaining hits are history in `work/`.
   - The README re-wording describes code, and no decision moves: the text was first written by agent PR 7746 (`113470b685`), and 8145 scoped the change.
   - Cost: the targeted topo and geom-brep spline set, single-thread, best of 2, takes 27.7 s on main and 28.0 s at head. The largest row (face_reading 20.2 → 20.7 s) is within noise.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q8. I read `walk.rs` end to end.

- **S1** (Q2/Q5) `walk.rs:109–116`, the `BISECTIONS` doc. Sure.
  - It says "64, past the 53 an f64 shadow can halve before it closes on adjacent f64s, which ends each loop first". `sign_change` has no shadow test and no adjacency stop, and a bracket near 0 needs up to about 1075 halvings.
  - The sentence predates this PR (it is word for word on main), but this PR is the first to lean on adjacency (finding 1).
- **S2** (Q4, half-fix) `roots.rs:179–185, 205`. Likely.
  - `StoreRefusal::said(Unbounded)` was re-worded because "a bracket no longer can" be shallow. But `Unsettled::Reach`'s doc ("A near-tangency, or a carrier far larger than the band resolves") and its `said` ("a crossing too shallow, or on too large a carrier…") still blame shallowness.
  - The composite's `Reach` now comes from `Each::Stretch`, `decide_every` reading `Neither`, or an unbounded speed.
  - Sweep the other user-facing texts that name the old cause.
- **S3** (Q4) `work/splice/a-joined-ends-run-is-certified-from-the-proposed-root-on-a-torus.md` (open, P2) is about `every_candidates`' run fallback, which this PR deletes. It is left open and not mentioned in the PR. Sure.
- **S4** (Q3) `reduce.rs` `end_rule_rows::the_spline_count_reads_a_joined_end_through_the_trim`. Unsure.
  - It accepts `In | OnEdge` for a root 2K·ε inside the edge, which is two escalations at any ε, since the fixture scales with the band.
  - The disjunction cannot go red when the reading degrades from In to OnEdge, and the PR body reports `In`.
  - The latest commit's message suggests an ε row produced OnEdge. If so, the "2K·ε inside" premise is off at that row and is worth a sentence.
- **S5** (Q3) `enclosure_rows.rs`. Sure.
  - Every fixture is a single straight Bézier crossing at t ≈ 0.3–0.37. There is no knot, no curved or rational carrier, no near end, and no t near the parameter origin, and the exact `point` oracle handles one Bézier piece only.
  - The row cannot go red for finding 1's class. My oracle covers the rest and found them sound.
- **S6** (Q1) `certify.rs` `changes_sign`. Likely.
  - Folding the conic's and composite's re-reads into one closure is a good consolidation.
  - It tests `sign_of(side(lo) * side(hi))`. At f64, a product of two residuals below about 1e-162 underflows to 0 and passes as `Zero` on a bracket with no sign change. The walk instead proves each end's sign separately (`closed`), so these are two spellings of one check.
  - Pre-existing for the conic.
- **S7** (Q6) The `past_the_end`-on-`Meter` deviation. Likely.
  - It is disclosed, and I exercised it: no drops.
  - It is pinned only through three `curved_lane_spline_rows` (per the body; I did not run an arm-removed mutant), and the claim "no fixture reaches" the new `Meter` refusal carries no row.
  - Better than the brief's letter, but its pin is indirect.
- **S8** (Q2) `walk.rs` `settle`. Unsure. It maps `Meeting::Touch` to `Bracket::end(t)` (`crosses:false`) although a touch is never proposed; the bracket built there is dead.

## Executed

- Head and base builds (geom-brep and topo tests) in separate target dirs.
- PR filter at head: 440/440.
- Probe test (`own_probe`, local only): 180 fixtures × {f64, Interval, Dual64}, dumped as bits, checked by a Python `Fraction` oracle, and also run on base for the main/head comparison. I instrumented the `Meter` arm locally.
- 9 mutants (M1, M1b, M2, M3, M4-16, M4-40, M5, M6, M7) against the 107 geom-brep composite, store, end_rule and door rows plus the oracle.
- Timing (above). Slow-set test on base and head. Python suite on base and head.
- Not done: demos; topo-level re-oracle of face_reading and end_rule; the arm-removed mutant for `past_the_end`; a C1-knot fixture for M3.
- Isolation: I read no `scalar/review-composite-*` branch, no `analysis/` branch, and no PR 9147 comments. From GitHub I fetched only the PR body, 8145's comments by `evgunter`, and run 49084852593's slow-job log.

## Deviations

- `past_the_end` on `Meter`: better than the letter (without it, three rows refuse). No follow-up owed; see S7.
- The f64 real-number reading: owed and scheduled (P3 wording row). It is consistent with ratified text.
- Python not compared with main on unpinned answers (disclosed): I closed the pinned half (both trees 1079 OK). Unpinned answers remain unmeasured, and that is unscheduled.
