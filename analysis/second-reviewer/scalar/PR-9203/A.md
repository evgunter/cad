# Review: PR 9203 at frozen head `d4ec31e2729f` (unit diff `331a833e0..d4ec31e27`)

**Verdict: NOT-MERGEABLE-AS-IS.** Two MAJORs: the `f64` bracket is not a proof (claim 1), and a committed row is red at eps 1e-12 at the head and green at the base. The design (one search, one admission, reach to the readers) is sound at `Interval` and the dual side is right.
Rows and oracle: branch `scalar/review-one-foot-X` (commit `<commit>`), `crates/geom/tests/curves/review_one_foot_X_probes.rs` and `review_one_foot_X_oracle.py`. Two of its rows are red at the head by design.

## Findings

1. **MAJOR, DEMONSTRATED. The `f64` bracket is the sign of a rounded product, not a proof, and is not posed first.** `one_foot.rs:217-238` reads `prove("curve_foot_bracket", sign_of(g(a)·g(b)))` at `Band::least()`, which at `f64` is the bare sign of the rounded number (`predicate.rs:3906`). Nothing reads a lever against the rounding reach. The bisection that follows runs on the same sign (`one_foot.rs:245-258`), and the door cannot catch it: it checks only that the candidate is in the bracket and its residual reads zero.
   - Exact rational oracle (rational quadratic Béziers, the curve the stored numbers state): **81 of 100 "proved" brackets hold no exact sign change** (row `the_bracket_called_proved_changes_sign_exactly_at_f64`, red; the Python oracle agrees).
   - Shallow feet (point near the centre of curvature), exact foot outside the stored bracket: up to **2.0e-5 m = 2.0e4 band zeros** with one root (arc r = 500 m about (900, 900), point 1e-6 m from the centre; claimed reach 3.7e-13 m); 4.8e3 zeros with the same arc at the origin; 422 zeros on a 1 m parabola at (900, 900). Near-double foot: 3.6e5 zeros.
   - Steep feet (points 1e-10 m from the carrier), carriers at (±900, 900): exact foot outside by up to 1.2e-13 m. Through the public reading, **14 of 28 `On` readings have the exact foot farther along than the `reach` they hand on, by up to 105×** (1e-4 zero at 1e-9; 0.12 zero at 1e-12).
   - At `Interval` all 100 brackets hold the exact root (the one wide one holds all three roots of a near-double foot). Each end's sign is an enclosure proof there.
   - This is 9147's shallow-root defect repeated, and it rests on today's door in the way the brief asks about. Scale: a reader takes the reach only where the gap is in the zero, and there the foot is steep, so the measured miss at a reader is the 1e-13 m figure, not the 2e-5 m one. The shallow figures are what `Foot::seed()` consumers and a dual's tangent see.

2. **MAJOR, DEMONSTRATED. A committed row is red at eps 1e-12 at the head and green at the base.** `geom-brep curve_face::rows::a_vertex_in_the_band_of_a_thin_ellipse_is_on_it` (`curve_face/rows.rs:299`): `1000 at 1.3: Escalated curve_carrier_gap 1.405e-12`, band zero 1e-12. Run at `331a833e0` with the same eps: PASS. The carrier is a 1000 m ellipse, inside the session box.
   - Same cause, my probe: an 800 × 400 m ellipse, a point of the ellipse itself (gap exactly 0) at t = 5, band zero 1e-12: refused `curve_carrier_gap`, reach 1.38e-12 m.
   - So the PR body's "kernel's frontier at f64" at semi-axes 1e6 to 1e9 m understates it. The 25 listed poses are outside the box (confirmed: 6 at 1e-9/1e9, 7 at 1e-12/1e6, 12 at 1e-12/1e9; 18 `f64`, 7 `Interval`), but at an admitted eps of 1e-12 any carrier whose speed times two ulps of `1 + |t|` passes the zero (about 300 m per radian upward) now refuses a point that lies on it.
   - The lane ran the 1e-12 rows only for `arc_held_rows` and `order_rows` and left the rest to the gate; no gate ran (finding 3).

3. **MINOR, DEMONSTRATED. No gate has run on the frozen head.** Its only check is `merge ref`, concluded **failure** (run 49163061647): PR 9203 conflicts with `main` (`mergeable_state: dirty`), so CI created no run. The lane's comment says the runs are "queued". Nothing in this verdict rests on a hosted green.

4. **MINOR, DEMONSTRATED. The held end's proof is the same rounded sign.** `one_foot.rs:192-213`. With the interval's lower end set a little off the free candidate, **48 of 326 claimed ends stand where the exact residual points into the interval**, the exact foot up to 4.8e3 zeros inside (shallow), and they leave as `Held::Model` with reach 0 (`on_carrier.rs:736-745`). Row `a_held_end_is_claimed_only_where_the_exact_residual_points_out_at_f64`, red. Mutant: answering the end without the proof is green across all four crates.

5. **MINOR, DEMONSTRATED. A search that stalls admits a farthest point, and a foot's gap can now be worse than its seed's.** Gauss–Newton moves by `κd` per step near the evolute, so 32 steps stop short; the bracket then doubles to as much as `(1 + |t|)/8` wide and takes the nearest sign change of either direction. Parabola, point 1e-2 past the centre of curvature, seed 0.51: admitted candidate 0.49999999995, a local maximum of the distance, gap 1.0100000 against the seed's 1.0099980, reach 1.3e-15 m. `rising` is computed (`one_foot.rs:247`) and never used to refuse. The old polish kept only steps that shrank the gap; `on_carrier.rs:36-37` still promises "the foot's gap is never worse than its seed's". No verdict moves (`On` rests on the gap), but `.seed()` consumers get a worse start. The doubling does terminate: at most 48 widenings and 64 bisections, twice.

6. **MINOR, DEMONSTRATED. Most of the new reader guarantees are unpinned** (env-switched mutants, one at a time; geom + geom-brep 3,559 tests, topo + sweep 8,114):
   | Mutant | Result |
   |---|---|
   | halve `Enclosed::length` | red: `the_admitted_foots_enclosure…`, one `arc_held` row |
   | accept the bracket without its proof | red: same two |
   | skip the bisection | red: `the_admitted_foots_enclosure…` |
   | dual tangent set to zero | red: `a_dual_foot_is_its_bases_bit_for_bit` |
   | drop the reach from `Foot::on_carrier`'s gap | red only in two `arc_held` stress rows (1e6 to 1e9 m); topo not run |
   | held end without its proof | **green**, all four crates |
   | an unadmitted seed read as admitted | **green**, all four crates |
   | drop the reach from the window (`section_site_foot_window`) | **green**, all four crates |
   | `gap_within_eps_along` ignoring `along` | **green**, all four crates |
   | drop the reach from `foot_along` | **green** on geom + geom-brep; topo not run |
   | drop `along` from `within_span` | **green** on geom + geom-brep; topo not run |
   No row names `curve_carrier_unadmitted`, `curve_foot_held_end`, `section_site_foot_window`, `curve_foot_lift_slope` or `FootRefusal::FlatSlope`.

7. **MINOR, BY-INSPECTION (grep). A fourth stored curve foot is outside the door.** `step-import/src/build.rs:1446-1465` `spline_end_param`: `NurbsCurve3::project_from_seed`, its `t` stored as a built spline edge's ends and ordered by a bare `t1 <= t0` (`build.rs:2723-2725`). Concrete at `f64`, so no marker. The PR's sweep names `project_from_seed` / `.project(` callers as its pattern and does not list this one.

8. **MINOR, BY-INSPECTION. `FlatSlope` is typed and then discarded by both generic callers** (`on_carrier.rs:761` `Err(_) => from`; `pair_section.rs` `polished`, `let Ok(..) else`), and a failed admission returns the raw seed, not the search's iterate. At `Dual64` the slope's sign is the `f64` sign, so only an exact zero refuses; a straddle is reachable only over an `Interval` base.

9. **NOTE, DEMONSTRATED. Not this PR's:** `topo replace_face::spline_corner::a_corner_root_inside_the_carrier_is_admitted_through_the_crossing_door` (`replace_face.rs:7226`, "the reach is … a few scalars: 1.1e-16") is red at eps 1e-12 at the base `331a833e0` and at the head. It is the door lane's row.

10. **NOTE, BY-INSPECTION.** `Foot::seed()` (`on_carrier.rs:166`) hands an admitted `T` out without its bound (`pose.rs` `foot(..).seed()`, `walk.rs` `polished_feet`). `within_span` allows for `along` at the stop end only; `turn.at_or_above(t, span.0)` (`pair_section.rs:4112`) is read for the one candidate, which `at_node` covers only while `along` is under the zero (true today, since `On` requires it). At `Interval` the held-end proof is read at the midpoint of the hold's end and the end returned is the whole enclosure. `replace_face`: a root admitted exactly at a domain end is no longer "clamped", and an end whose sign is not decided becomes `ReanchorInconclusive` where it was collapse or past-end.

## Claims

1. **Falsified at `f64`** (finding 1). **Held at `Interval`.**
2. **Held.** Conic and spiric: a window bound about the bracket's middle (`carrier_speed.rs:126-162`); spline and rational spline: the whole carrier's sup. Sampled speed over the bound on an ellipse (2000 × 0.5), a parabola, a rational arc and one with a 1e-3 middle weight: at most 1.0. The documented exception stands (a rational spline's bound at `f64` is round-to-nearest). The length is still shorter than the true candidate spread, because of finding 1, not because of the speed.
3. **Partly falsified** (finding 5). `the_seed_decides_which_stationary_point_is_the_foot` still pins two seeds to two answers. Termination is bounded.
4. **Falsified at `f64`** (finding 4). The parameter is the model's, so there is no number to admit; that the end is the foot is a searched conclusion with no bound.
5. **Held.** Value channel bit for bit at `Dual64` on an ellipse, a parabola and a rational arc; tangent against a central difference agrees to 1e-9 relative on all three. No zero tangent on any path: the held end is the hold's own `T`, closed forms are computed at `T`, a failure returns the caller's seed. `Dual<Interval>`: it encloses each member's `−g_p/g′` at the one stored number, which is not the derivative of that member's own root (the two differ by the member's root offset times `∂(g_p/g′)/∂t`). It is the quantity `StoresCrossing` documents, disclosed in both.
6. **Held** for direction, scalar and units at each reader (`gap + reach` in the zero; window `window − moved − along − reach > 0`; `|a|/fall + reach`; `ε − (gap ± along)` with near, far and straddle; `read_ends`), subject to finding 1 and the start-side note in finding 10.
7. **Not falsified inside the box at the default eps, by inspection.** `On` requires the reach under the zero and a stored end requires `along` within ε, so no kept reader sees two definite verdicts unless K < 2 with a reach near the zero. Missing from the table: `Foot::seed()` consumers, `Foot::least`, `containment.rs:1053`, `edge_join.rs:1018`, and step-import. The "owed" items have no row filed.
8. **Partly falsified** (finding 2). Otherwise as stated: default eps green on geom, geom-brep, topo, sweep (11,677); eps 1e-6 green; python suite 1,079 OK (2 skipped); editor-core + step-import 3,790 green; tour demo 101 green including the 1e-12 walk. Not built at base: the python suite (head was all green).
9. See finding 6.
10. **Measured.** 91 `geom::StoresFoot` bounds in 25 topo and sweep files. Re-bounding every one onto `geom_brep::ScalarLanes` compiles the topo lib except one site: `ring_path.rs:832`, which calls `path.parity` at `T::Value` and so needs the value channel to hold the bound. Sweep's lib was not reached by that check, and test targets were not checked. The `Region`/`Paths`/`Legs` headers now exclude `Sym<Dual64>` and `Sym<DualInterval>` (they decide, they do not certify); `ScalarLanes` excludes them too and nothing in the tree instantiates them. Either spelling works; `ScalarLanes` everywhere needs one `Value` bound.
11. **Held.** Same rule and same shape. Differences: the `Sym` impl (`StoresCrossing` asks `Certifies + CertifiedBounds`, `StoresFoot` only `Certifies`), the dual's base bound (`StoresFoot` adds `Decide<Value = B>`), separate seals, and the dual lift body written twice. `geom-brep/probe → geom/probe` is the right mechanism; `cargo check --features probe` passes on geom and geom-brep.
12. **Found one** (finding 7). No other curve-foot Newton reaching a body turned up in kernel sources.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7; Q8 on `one_foot.rs` and `on_carrier.rs` end to end (not on `pair_section.rs` or `replace_face.rs`, the largest files touched).

- **S1 (Q1, sure).** "A foot and what holds it" has at least six shapes: `on_carrier::Held` (`on_carrier.rs:138`), `SplineFootAt` (`certify.rs:3126`), `replace_face::CarrierFoot`, `FootSearch` (`one_foot.rs:114`), `OnCarrier::On { reach }`, and `pair_section`'s bare `(T, f64)`, beside the crossing's `Candidates { Model, Within(Reach) }` (`curve_face/store.rs:218`). `Reach` is unwrapped to a bare `f64` at every site and its `across` dropped.
- **S2 (Q1, sure).** The search-then-admit assembly is written three times, each with its own `place`, `speed_hi`, `jet` and `base` closures and its own failure policy: `on_carrier.rs:703-762`, `certify.rs:3153-3186`, `pair_section.rs` `polished`. A fix closing "three solvers" minted three admissions. I would look at `spline_end_param` next.
- **S3 (Q1, likely).** "Decided for every candidate within a reach" already has a home, `geom_core::solved::decide_reaching` and `Reach::bands` (`solved.rs:150-190`); none of the five new readers calls it. `gap_within_eps_along` is a third spelling of near, far and straddle, on a different funnel from `gap_within_eps` (`decide_reported` + `Kept::of` against `decided`).
- **S4 (Q1/Q2, likely).** The dual lift is the same dozen lines in `curve_face/store.rs:328-365` and `one_foot.rs:421-446`; "one rule in two crates" is prose reconciling two spellings.
- **S5 (Q5/Q4, sure).** `on_carrier.rs`'s header and several item docs still describe the removed polish (lines 21-42, 46, 62-63, 100, 294, 599-601, 660-665), including the promise finding 5 breaks; the `curve_foot_polish` row name remains at `:1049`. This is the "code drifted from something meant to hold" case, not a stale sentence.
- **S6 (Q3, sure).** `one_foot/rows.rs` cannot see finding 1: its exact feet are 0.375, π/4, 0.5 and 0 on carriers at the origin, where the rounding is symmetric or absent, and its line and circle cases never reach the search in production. The "mutant narrowed by one band" (`rows.rs:158-163`) narrows a bracket about 4e-16 wide by 1e-9 on each side, so it only asserts the bracket is under two zeros wide.
- **S7 (Q3, likely).** The hairpin row lost its pin on which branch (`t.lo() > 0.5` became any `On`).
- **S8 (Q2, likely).** `prove`, whose doc reserves a metres-against-band question for `decide`, reads the metres window; and one decision on a product of two residuals stands for two signs (it can also underflow to zero).
- **S9 (Q6, sure).** The lane lists four deviations "each owing a follow-up" and "Rows filed: none". The measured claims ("≈1e-15 m on the suites' carriers", "1.3e-12 on a 2e-8 gap") have no guard; `containment.rs`'s `1e-2 * band.zero()` is a hand constant standing in for one.
- **S10 (Q7, likely).** `Held::Model` for an end the search concluded; `CarrierFoot` carrying `clamped: Option<f64>` beside `place: f64`; the `if along == 0.0` fast path; `speed_hi_between_at` returning a bare `T` that every caller immediately takes the upper bracket of, with that closure written three times.
- **S11 (Q2, unsure).** The lane renamed its `reach` locals to `along` because the `cover-kind-match` gate counted the word. I could not tell whether that is the gate working or being stepped around.
- **S12 (Q7, unsure).** `ders1_at` sits naturally beside `eval_at` and `deriv_at`; I have no objection to the place-taking evaluators themselves.

## What I executed
- Built the head into `/home/user/review-target`; ran geom, geom-brep, topo, sweep at default eps, 1e-6 and 1e-12; editor-core and step-import at default eps; the python suite (cdylib staged, `run_suite.py`); the tour demo suite (`ci-tour`).
- Base `331a833e0` built in its own tree for the two rows red at 1e-12 only.
- Probes: 100 fixtures against two exact oracles (Python `Fraction` with Sturm isolation; Rust `exact_q`), held ends, the public `On` reading, a stalled search, dual tangents by central difference, sampled speed bounds, an in-box ellipse at a 1e-12 band.
- Eleven mutants in a separate tree and target, switched by an env var.
- A scratch re-bound of the ripple onto `ScalarLanes` with `cargo check`; `--features probe` checks.
- Not done: wild demo, renders, the python suite at base, editor-core at other eps, three reader mutants on topo + sweep, test targets in the re-bound check. A disk-full episode voided one batch of mutant logs; those were re-run.

## Deviations
- **Sign change, not monotonicity** (disclosed): acceptable in itself and sound at `Interval`; at `f64` it is not a sign change either (finding 1). Owes the 9147 ruling's posing and a filed row.
- **The foot API takes a `band`** (disclosed): better than the brief.
- **Bounds ripple** (disclosed): correct as written; claim 10 has the measurement. Fix-list item at most.
- **Readers keeping their behaviour** (disclosed): reasonable at the default eps; owes a filed row, and the table is incomplete (claim 7).
- **`geom-brep/probe` enables `geom/probe`** (disclosed): right.
- **Silent:** the in-box refusal at 1e-12 (finding 2); the farthest-point admission and the lost gap promise (finding 5); `FlatSlope` discarded (finding 8); the hairpin row's loosened assertion; the `replace_face` clamp change (finding 10).
