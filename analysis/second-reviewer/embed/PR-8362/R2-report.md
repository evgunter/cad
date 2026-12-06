REVIEW — PR 8362 `embed/joint-lift` @ 4c77762e30 (base 2862e689ce). Full review + style lane. Probe branch: `embed/joint-lift-review-c1caeb` @ c42a9d882 (probes `crates/topo/src/pcurves/review_c1caeb_probes.rs`, `crates/sweep/tests/review_c1caeb_pole_band_probe.rs`; every mutant env-gated, `JL_MUT=<name>`, one build). No PR opened.

## Verdict: APPROVE-WITH-FIXES
The code does what the PR says on every reader I could reach. Nothing is wrong at runtime that a body reaches today. The fixes are claim and doc corrections, four test gaps where mutants survive, and the certified zero, which is applied to one reader where several read it.

Hosted CI on the frozen head (run 47632394605, pull_request, head 4c77762e30) is RED on two jobs:
(a) `test (kernel)`: slow-set row `lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch`, `ops_gate_finding_set_rows.rs` 2 vs listed 1. This file is not in the diff, so it is main's red (the PR discloses it). Note that its filing's title says "green on the hosted kernel job", and this run shows it red there.
(b) `corrupt input (release)`: `review_d18::torn_bodies_fail_reads_only_on_a_row_four_premise` panicked at `pcurves/site.rs:407` ("member of its own loop"). It is a random-seed fuzzer over torn bodies, `site.rs` is not in the diff, and main's last run of this job (at 2862e689c) was skipped. I could not reproduce it: the row is `cfg(not(debug_assertions))`, so it needs a release build. Not attributed by me: the orchestrator should check.

## MAJOR
None.

## MINOR
M1. **Claim 6 / 12 falsified: two pinned verdicts turned, not one.** DEMONSTRATED; class: doc or claim only. With 6b reverted (`JL_MUT=A7`, my probe p3), base reads `[PositiveArea, TouchingBoundary]` at 6 periods AND at 10 periods. Main's row expected that at every period ≠ 5. Head reads PositiveArea at all of them. The PR body, the unit's dated section, the two-definitions row and the charttail note each say "the face 6 periods below". The new verdict is right by my own measure: each face is read against the same geometry at 0 periods, so the region is identical and positive area is the true answer. The re-stated row is not weaker: it now pins PositiveArea at all six reads.

M2. **The certified zero is applied to one of five readers of "zero by structure".** DEMONSTRATED; class: code and contract. Probe p5: `Pcurve::stretched` (`pcurve_cache.rs:1740`, 40 lines below, `structure_bracket()==Some((0,0))`) reads the uncertified `[0,0]` that `coordinate_line` refuses. Result: coordinate_line false, stretched true. Unguarded siblings by inspection: `topo/src/cover.rs:1585`, `topo/src/link.rs:4178` (`plain_constant()==Some(0.0)`), and `clearance::monotone_axes` (`clearance.rs:4821`, via `injective::exactly`). No row files them. The invariant was found by this unit and protects only its own reader (style Q4).

M3. **Dual's `is_uncertified` misses the derivative.** DEMONSTRATED; class: code and contract. Probe p4: at `Dual<Interval>`, a cos coefficient whose value is a certified 0 and whose derivative is an uncertified `[0,0]` (`sqrt([-1,0])`) holds a line. `Dual::plain_constant` accepts the derivative's bounds (`dual.rs:938`). `is_uncertified` asks the value channel only (`dual.rs:647`). So the coefficient is read as a structural zero although its derivative encloses another expression, which is the case the method exists to refuse. I found no production `Dual<Interval>` pcurve that does this; reachability is by inspection only.

M4. **Test gaps: four mutants survive the author's rows** (all built, one build; each red only on my own probe row). DEMONSTRATED; class: test gap.
  - M5 (enclosure drops the entering value): survives `a_joints_enclosure_holds_its_point_and_both_values`. Its premise excludes the failing mode: at the cut `point == entering`, and at the exact corner all three are one value. Red only on my p8 (a corner over a computed span, entering y = ±1.8e-16).
  - M1 (`lift_run_way` answers InRun where a sign is not shown): survives every author row. Red only on p7.
  - M3 (length check removed): survives everything; no row pins the panic.
  - M6 (`is_uncertified` false at `Sym`): survives everything; no row exercises Sym. Whether a `Sym<Interval>` literal can carry an uncertified value (via `chosen_point`) I could not tell.

M5. **The length check fails loud only on some lifts** (claim 4). DEMONSTRATED; class: contract and doc. Probe p1: `runs` on a one-row lift handed a seven-entry `SingularJoints` returns `Ok`. `kind` is never called when the loop is one run, so `runs`' "# Panics where singular is another lift's" is false there. `SingularJoints` is `Clone` and tied to its lift by length alone. It cannot be forged from production: the field is private, there is no `Default`, and `stated_for_tests` is `cfg(test)`.

M6. **Doc falsified: `Joint::point`.** DEMONSTRATED; class: doc. The doc says "the meet at a Corner, the entering image's own value everywhere else". Probe p2: at a `Singular` joint between a column and a row, `point` is the meet (0.25, 1.0) and entering is (0.5, 1.0), because `joint_point` → `corner()` does not read the incidence. I know no body that reaches this, since a pole's latitude is never an edge; it was found with a stated lift.

M7. **`JointKind`'s doc says "never off a value"; `InRun` vs `Reverses` is a proved sign of a rate** (`k_stats::prove` on `Margin::of(rate)`). BY-INSPECTION; class: doc. At f64 a rate of 1e-300 is shown positive; at Interval a rate straddling zero is Reverses (p7). The kinds can therefore differ by scalar on the same image. `Reverses`' "or is not shown for either" reads as "neither"; the code breaks where either is not shown.

M8. **`singular_joints` adds a refusal path to `rectangle_patch` whose answer `trim_rectangle` re-derives.** BY-INSPECTION, with a probe of the Err; class: code. `trim_rectangle`'s `held` re-groups consecutive runs by axis and exact value (`quad_lane.rs:~1515-1530`). So a singular or reversal break in `runs` is merged back or split by value, exactly as on main. The only production consumer of the new break is therefore a no-op, but its `Indeterminate` is a new `QuadratureUnsupported` that main did not raise. Reachable where the props band differs from the mint's; I did not trace where the props band comes from.
  Probe (analytic, test-only reach): a sphere face whose joints sit δ off the pole. `singular_joints` gives Ok at every ε < δ/5, and `Err(Indeterminate{predicate: "chart_singularity_at_vertex", margin ≈ δ})` for δ/5 ≤ ε ≤ δ (δ = 1e-2 and 1e-3). This is a typed error with no recourse; quad_lane maps it to text without a recourse. At δ ≤ 1e-4 the revolve itself refuses first.

## NOTE
N1. Claim 1 held. My sweep was shaped by variant matches (`IsoLine{..} | IsoArc`, `winding: 0`, `.held_line()`) rather than identifiers. Hits: `clearance.rs:4189` (`iso_bounded_domain`), `clearance.rs:4827`/`4860`, `quad_lane.rs:1246` and `1810`, `spline_trim.rs:1279`, `spline_known.rs:104`, `mesh/src/chords.rs:667`, `description.rs:293` (`row_of`, NURBS domain sides). Each is spline-only or not a lift path, as the PR disposes. No `held_line` caller can be handed a harmonic image on a path I found.
N2. Claim 3. `runs` has one production reader, `trim_rectangle`, which re-merges by value (M8). So a run broken where it need not be is harmless there, and a joined run with two different values is split by `held` and then refused or jump-read. Attacks run:
  - one-image loop: closes on itself, joint InRun (p9);
  - two-image loop out and back: both joints Reverses, two runs;
  - open run: Unjoined;
  - a winding loop: covered (A3/M4 go red);
  - rows a rounding apart: one run, but `HeldRun` states NO run line. The unit row's "its line the enclosure of its members' stated lines" is not implemented (spec deviation SD2).
N3. Claim 5. The hull of M, P and Q holds the truth whenever any one of them does. On a twin or wrapped sheet the rows are already in the lift's frame. `joint_defect`'s values are unmoved by construction: the same expressions, and `before(i) == (i+n-1)%n` on a closing loop. The six-row log spot-check was not run; quad_lane's value-pinned rows are green.
N4. Claim 6 controls: `r2_flush_cylinder_seat_declines_touching_boundary` stays TouchingBoundary on the head and under A7. A second control the PR did not name, `topo::all mate5_cyl_eps_rung::a_half_period_tie_answers_on_both_branches` (two half-cylinders touching along meridians, TouchingBoundary), is green on the head and under A7. The meet silently replaces an image's own end, and chart_region checks the gap nowhere; it is bounded only by the mint's joint decision at its band (unchanged from the iso case).
N5. Claim 7: "moot" holds for today's readers. But main's definition is scalar-dependent on the same body: the 82 Sym cylinder rulings are no line at Sym and a line at f64/Interval, so `runs` is `NotHeld` at Sym on those faces. That is latent for the certificate's half (`iso_of`). Unseen by the population: a cone at the symbolic scalar and a tilted torus. NURBS faces have no harmonic images.
N6. Claim 8 Q3: the sweep row's "bit for bit" equalities compare `Lift::joint`'s fields with the very accessors it is built from (`point: self.joint_point(i)`; `corner()` is `Point2::new(a.value, b.value)`), so they are identities. The non-trivial assertions are the held coordinate at entry and the corner count per surface kind. `bodies()` uses `filter_map(.ok())`, so a pose that fails to build drops silently.
N7. Claim 2: every implementor is in geom-core (f64, Interval, Dual, Sym, Probe). The f64, Interval, Sym and Probe answers are right; Dual's is not (M3). I did not build the other roots. The pin builds its `[0,0]` honestly but only in `a`. My p6 covers `b` and `l` (green; red under A6). A required method on `Real` is the wrong home in my view: see S1.

## Mutants (built; red rows; "p*" are mine)
- A1 reversal break removed → `two_rows_running_opposite_ways_are_two_runs`, p9.
- A2 singular break removed → `two_meridians_meeting_at_a_pole_are_two_runs`, sweep `the_octants_meridians_are_two_runs_at_its_pole`.
- A3 closure joined where it winds → `a_loop_that_winds_joins_no_run_at_its_closure`.
- A4 enclosure drops arriving → `a_joints_enclosure_holds…`, p8.
- A5 harmonic arm removed → geom-brep `a_coordinate_lines_structural_zero_is_certified` and `a_harmonic_holds_a_coordinate_line_only_by_structure`; topo `a_harmonic_row_meets_a_harmonic_column_at_the_meet` and the pole-slit row; all three sweep pins (incl. the slow one).
- A6 certified check removed → geom-brep `…structural_zero_is_certified`, p6.
- A7 6b reverted → the pole-slit row, p3.
- M1 InRun on an unshown sign → p7 only (SURVIVES the author's rows).
- M2 `singular_joints` empty on a chart with a singular set → sweep octant row only (no topo row).
- M3 length check removed → none (SURVIVES).
- M4 `before(0)` joins whenever the loop is whole → `a_loop_that_winds_joins…`.
- M5 enclosure drops entering → p8 only (SURVIVES).
- M6 `is_uncertified` false at Sym → none (SURVIVES).
- M7 `pcurve_entry` takes the meet for a non-line image → `chart_region::tests::the_tilted_cut_exclusion_is_typed_at_body_level`.
The sweep pins go red under A2, A5 and M2 only.

## Timings (gate profile env, wrapper, this box, alone ×3)
- sweep harmonic-meet row: 0.407, 0.405, 0.417 s, so the slow set is right.
- octant row: 0.028–0.036 s.
- three-arc row: 0.129–0.143 s.
What the fast gate loses by the move: the built-body Interval corners on cylinder, torus and sphere, and the `Lift::joint` ≡ hand-assembly check. A5 is still caught in the fast set (the octant and three-arc rows, the topo stated row).

## Style (questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8 in part; Q6 via the spec deviations)
- S1 `real.rs:610-620`, `pcurve_cache.rs:1700`: "zero by structure" is now `plain_constant()==Some(0) && !is_uncertified()`, two predicates on two traits that every reader must remember to pair. `SpanLocate::plain_constant`'s own doc already says None is the conservative answer for a value carrying more than its value, so the Interval impl answering None for an uncertified point looks like the one home. The fix mints its own defect: the siblings in M2 did not get the pair. likely.
- S2 `dual.rs:647` vs `dual.rs:938`: Dual's two halves of one question read different channels (value only vs value and derivative). sure.
- S3 `real.rs`: `is_poison` (NaI or empty), `is_uncertified` (below Def) and `structure_bracket`'s `!is_poison` are three notions of "a bracket a structure reader may trust", one more vocabulary. likely.
- S4 `lift.rs` `SingularJoints(Vec<bool>)`: an invariant held by convention (Clone, length-only tie, checked inside a per-joint fn and skipped on one-run lifts) where the type could carry its lift. likely.
- S5 `quad_lane.rs:1307` against `1515-1530`: incidence computed and then re-derived by value in `held`. Two decisions of where a side breaks, one of them inert. likely.
- S6 `quad_lane.rs:1687` `unreachable!` on `arriving == None` rests on `trim_rectangle`'s winding check upstream, another invariant held by convention. likely.
- S7 `chart_region.rs:2703`: an `unreachable!` iso arm left in the match after the early return. The match no longer decides what it lists. unsure.
- S8 `quad_lane.rs` tests (9 sites): `&crate::props::quad_lane::tests::off(lift.rows().len())` repeated, plus brace-wrapped `{ let n = …; }` blocks. `off()` is also duplicated in `joint_kind_rows.rs:67`. sure (taste).
- S9 `the_lift_reads_one_held_line.rs`: identity assertions (N6) and silent pose drops. sure / likely.
- S10 `joint_kind_rows.rs` enclosure row: its premise excludes the entering mode (M5 survives). sure.
- S11 `lift.rs` JointKind and Joint docs (M6, M7). sure.
- S12 `quad_lane.rs` `trim_rectangle` doc still says "grouped into runs on one held axis there are exactly four", but runs now break by kind and `held` re-groups. Stale premise (Q4). likely.
- S13 `lift.rs` `kind`: a one-row closed loop's joint is to itself and reads InRun (p9). Harmless, but a self-joint read as a cut. unsure.
- S14 `work/select/a-shared-rows-held-channel…`: says "Read, not measured" in its header, then labels a section "(measured)". unsure.
Q8: I read `lift.rs` lines 1–~1000 and the diff whole; I did not read ~1000–1252 (`read_with`'s tail, `decided`). I read every added or re-stated row in full.

## Spec deviations
- SD1 (disclosed): the spec's incidence is "already decided"; the PR re-decides it at the caller's band, which adds an Err path (M8).
- SD2 (undisclosed): the run rule "one run, its line the enclosure of its members' lines" is not implemented. `HeldRun` keeps each member's line and leaves "one value" to the reader.
- SD3 (disclosed, improvement): `coordinate_line` comes from PR 8328 instead of widening `held_line`.
- SD4 (improvement): the kinds `Reverses` and `Unjoined` beyond the spec's four.
Left open with no row: M2's siblings, M3, M5's partial check, and S12.

## Rubric
- idiom and structure 3: the kinds and runs are one decision, cleanly; but a predicate is split across two traits (S1, S2), and a newtype is tied to its lift by convention (S4) and only consumed by a re-deriving reader (S5).
- test quality 3: the A-mutants are real, but four of my seven mutants survive, and the sweep row's "bit for bit" is mostly identities.
- doc and comment honesty 3: two doc sentences are false (M6, M7), and "one verdict turned" is repeated in four places (M1).

## Executed vs read
Executed:
- the gate-profile build of topo, sweep and geom-brep;
- the new rows and controls on the head;
- 9 probes plus the sweep pole-band probe;
- 14 mutants against topo, geom-brep and sweep (the sweep pins, the slow one included);
- timings ×3;
- the hosted check-runs and annotations.
Read only:
- the tour walk, the three-ε runs, the base differential, the six-row log spot-check, the tour verdicts and the base red list on both trees (not run: a second cold build of the base and a release build did not fit);
- the other cargo roots (not built).
Wall-clock: about 57 minutes, including 12.5 minutes of cold build.
