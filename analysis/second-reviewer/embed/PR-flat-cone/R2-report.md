REVIEW — PR 9652 `embed/flat-cone-routed` @ d74ad080b3 (full review + style lane). Probe branch `embed/flat-cone-review-84a005` (f931853622).

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. `jet_along` held every check I could throw at it, and no crossing read Embedded. The fixes are claim/doc/test-gap items: the PR body's mutant account is wrong; two rows' "red with the centred form off" are now false; the meet on the framed path is unpinned; the filed row is unbanded and its premise is measurable now.

## Claims
1. **HELD — `jet_along` encloses the rate.**
   - By inspection, each arm is `Surface::jet` / `revolved_jet` with `R = n·radial = harmonic(p, q)` and `T = n·tangential = harmonic(q, −p)` (azimuth.rs `of_legs`: radial `u_ref·c + v_ref·s`, tangential `−u_ref·s + v_ref·c`). The sphere is `revolved(0, r)`. The cone's `du = T·v·sin α`, `duv = T·sin α` and `dvv = 0` hold at the apex, since the forms are polynomial in v. The spindle is the same closed form at a signed major (lemon included).
   - `ArcWindow::extent` is sound at Interval: its crest test `A·cos h ≤ p·cos m + q·sin m` is exact, and an undecided case hulls both arms. Its window is built from the exact f64 ends.
   - **Probe** `geom surfaces::along::review_probe::review_jet_along_encloses_every_realization`:
     - Random right-handed frames; n random, along the axis, `3·u_ref`, or the axis + 1e-7.
     - All 7 kinds, apple and lemon spindles included. u windows from 0 to 13 rad, reversed, starting at 0, ±2π or random. v windows across the cone's apex, onto both sphere poles, and over a torus's two turns.
     - Half the cases on data widened ±1e-9, with two random realizations inside the brackets.
     - Samples on a 9×9 grid, plus every crest and trough of the leg harmonics, plus v at 0, ±π/2 and ±π.
     - The truth is `Surface<Interval>::jet` at the point dotted with n, a rigorous enclosure. A miss is disjointness, with zero slack.
     - **0 misses in 3.17M–3.21M readings at each of 4 seeds.**
   - **Probe** `review_jet_along_meets_the_world_box`: the framed reading meets the world box in all 7000 readings and is never wider than it.
2. **HELD on soundness; the brief's premise is CORRECTED.** No framed reading is met with the world reading. On a framed chart the framed path replaces the world one everywhere:
   - `rates_on` (inj.rs:18556) meets the framed direct reading with the framed centred form only; `boxed` is not computed.
   - `curving` (1987), `cornered` (2036), the corner sine (19456) and `monotone` (23075) take the framed value alone.
   - This is sound: each is an enclosure of the same number.
   - **Residual world reads** (head line numbers), each a point, a norm, an edge rate or a disclosed residue:
     - `rect_jet` speeds at 11685, 13559, 13786 and 17097;
     - `lens_leaves`'s Φ_v at 14231 and 16179 (residue in the row);
     - `shared_normal` point jet at 3780; point_jet normals at 20236 and 21024;
     - the chart-curve rate at 12288; vertex metrics at 14875, 15055 and 15361;
     - the divisors `|Φ_w|` (sign_on 19392, tied_read 2627) and `|Φ_xy|` (19459);
     - curving's `fw.norm²` and cornered's `speed` (world, residue).
   - I found no rate read off a world box that the sweep missed.
3. **HELD WITH A CORRECTION.** No reader takes `None` as zero or as certified; every site falls back by `match`/`map_or_else`.
   - The fallback is not exactly the old path: `tied_read` and `plane_side` now go through `rate_on`, so on a C¹ spline chart they are met with the world centred form. Before, they read `psi.rate` over the box raw. That is tighter and sound, and the rates row says so, but the PR body's "its readers keep the world path" is not exact.
   - `spline0` (a spline answered with zeros) goes red on the geom fuzz row and on 6 topo rows: `a_banded_corner_beside_a_pole…`, `a_spline_side_reads_a_plane_off_its_restricted_iso_net`, `a_weight_the_net_cannot_certify…`, `the_corner_beside_a_reflex_corner…`, `the_opposite_quadrants_corner…` and `the_centred_rate_is_asked_only_on_a_chart_c1_by_its_knots`.
4. **Mutants.** Each is behind `REVIEW_MUT=<name>` on the probe branch, all in one build. The topo set run is `topo-<hash> injective:: clearance::` (837 rows); "red" names the rows.
   - **`leg`** (T's sign) — geom fuzz red; my fuzz red (224k misses); **12 topo rows red**, e.g. `margin_rows::a_departures_rate_is_read_as_a_sine_whatever_the_charts_speed` (`Some(Negative)` for `Positive`), `presentation_rows::a_side_on_a_meridian…` (Positive for Negative), `posed_rows::the_monotone_arm_holds_by_its_eigenvalues_sign_however_small` and `rates_on_rows::the_centred_rate_holds_the_rate_on_every_term`.
     - In sweep, the slow-set rows `a_cone_cut_through_its_axis_holds_at_its_apex_in_every_pose` and `a_quarter_balls_lens_caps_hold_read_at_each_pole` go red (TurnContradicted, refused).
     - **Body rows that kill it:** the probe `review_tipped_half_revolutions`'s untipped half cone, half torus and half ball (revolved π; the plane end faces have n ⊥ axis, so T decides the departure across the meridian/ruling side). Under `leg` each reads `Refused(TurnContradicted)` instead of Holds.
     - The PR body's "only the geom row kills it" is FALSE (MINOR, doc/claim).
   - **`legr`** (R's sign) — geom fuzz red; 5 topo rows.
   - **`cossin`** (cos/sin swapped) — geom fuzz red; 14 topo rows, including the moved `a_plane_side_undecided_over_a_wide_cell_splits_the_lens`; sweep `a_cone_cut_through_its_axis…` red.
   - **`ends`** (harmonic narrowed to its ends' values) — geom fuzz red; my fuzz red (667k misses); topo: only `the_centred_rate_holds_the_rate_on_every_term`.
   - **`xterm`** (S_uv dropped in the Affine map) — 3 topo rows (`a_pole_is_read_by_the_sines_limit…`, `a_cell_holding_the_planes_crossing…`, `the_centred_rate_holds…`).
   - **`centredx`** (framed centred cross term dropped) — 2 topo rows.
   - **`transpose`** (Affine linear part transposed) — 21 topo rows (e.g. `faces_sharing_a_vertex_alone_are_parted_piece_by_piece`, `an_acute_corner_overlapped_or_pierced_is_never_parted`).
   - **`framedonly`** (meet → framed direct alone) — **SURVIVES all 837** (MINOR, test gap; see Style S6).
   - **`onside`** (on_side's circle arm off) — the meridian row **SURVIVES**; 3 others go red (`posed_rows::a_cone_crossing_a_posed_sphere_face_past_its_circle_is_not_certified`, `posed_rows::a_sphere_face_beside_a_circle_its_row_reads_by_enclosure_is_read_in_its_pose`, `tied_rows::a_cylinder_tangent_to_a_torus_along_its_equator…`).
   - **The flat-cone witness row passes under all 8 jet_along/Affine/meet mutants.** n ∥ axis makes p, q ≈ 0, so it pins only that the framed path is taken.
4b. **HELD.**
   - Probe `clearance::lens_pencil_rows::review_lens_plane_side_against_its_sampled_rate` replicates `pencil_plane_read` and samples `n·Φ_w·s` at f64 on a 41×41 grid of the presented rectangle:

     | reach | sampled `n·Φ_w·s` | head reads |
     |---|---|---|
     | 1.5 | [0.0685, 0.969] | Positive (right) |
     | 1.6 | [−0.028, 0.969] | Undecided (right: the true rate changes sign) |
     | 1.7 | [−0.125, 0.969] | Undecided (right) |
     | 1.8 | [−0.220, 0.969] | Undecided (right) |

     As built and re-posed are identical to the 13th digit. The new 1.7 case is a true straddle, where the old 1.5 case was a looseness artifact, so the row is better.
     - NOTE: `ask(1.5)` asserts `Some(Ok(_))`, not Positive.
   - The meridian row: centred now reads the plane through the meridian zero, which is right (`R(u₀) = 0`, so `n·S_v = 0` exactly). Dropping the contrast was right. But the row no longer pins its title's subject: `onside` leaves it green (MINOR, test gap).
5. **HELD (no Embedded on a crossing).**
   - The author's `a_base_tipped…` row was not re-run; it is in the slow set, and the run budget went to my probes.
   - My probe `review_tipped_half_revolutions` is a half cone, a quarter ball and a half-torus tube revolved π about y. One plane face is tipped about a line edge it shares with another plane, by ±0.05 and ±0.002. Three poses: as built, `SplitPose::Turned`'s motion, and 0.3 about z. Both scalars.
   - **Cone, hinge 0:** −0.05 and −0.002 read **Crossed** at both scalars in all 3 poses. +0.05 and +0.002 read Holds; the base half-disc drops off the wall, so nothing crosses, and the rule is consistent with exactly one tip direction crossing.
   - **Cone, hinge 1:** +0.05 Crossed in all poses; −0.05 Budget.
   - **Ball and torus:** every tipped reading is Uncertified or Budget, never Holds. Untipped, both hold at both scalars in all 3 poses.
   - Not convicted (refusals): the ball and torus crossings. That is the known "refused without a witness" gap.
6. **HELD.**
   - **Fast sets** (`cargo nextest run --profile ci -p geom -p topo -p sweep`, gate env, 4 threads):
     - head 8436 run with `-E 'not test(/review_/)'` (it also drops 794 pre-existing review-named rows): 8435 pass. Red: `tilted_cap_rows::an_unanswered_side_reading_leaves_one_escalation_on_one_thread_and_many`.
     - base b33772d2e6, whole: 9228/9230. The same red, plus `tilted_cap_rows::review_a_box_answering_on_another_aim_holds_its_witness_record`, which my head filter excluded.
     - On the 8434 rows in common: the same failure set; summed time head 340 s / base 381 s (noisy, the base run was contended). No fast-set row ≥ 1 s at head.
   - **Gate-profile timings, alone:**
     - the geom rows < 0.01 s;
     - the flat-cone row 1.23–1.31 s (slow set; 39/35/62/62 splits, 0 as built);
     - the lens row 0.18 s in the parallel pass. I could not re-time it alone at head: the base build overwrote the topo binary, since the shared target dir collides on hashes.
   - **Tour:** `embed_walk`, release, ε 1e-9, base b33772d2e6 against head (my probe build; the switches are off). Both runs were cut after 48 bodies, at the teapot scene's build, which is a geom-brep SSI and not this PR. The verdicts are identical on all 48. The split changes match the PR exactly: rocker 156→144, lily_lantern 50→0, lily_arch, lily_pedicel, lily_bud_a/b/c, tube_along_arc and hollowelbow. Time, base→head: lily_sepal_a/b/c 0.76/0.75/0.83 → 0.88/0.88/0.89 s; twisted_loft 1.49→1.56 s; twisted_duct_shadow_y 0.54→0.61 s; the 48 bodies summed 26.55→28.23 s (+6%). One run each, and the head's later bodies ran beside a niced build. The slowdown is real but smaller than the PR's (+38% on lily_sepal). It stays under the bars.
7. **Filings.**
   - **Closed row:** says what was measured. OK.
   - **Retitled rates row** title "…a linear separator's rates no longer do" (depend on pose) overclaims: on a spline chart they still do, as the four-sites row says (MINOR, claim).
   - **Four-sites row:** OK.
   - **Filed on_side row:**
     - It carries no `priority` and no `cost`. work/README.md §Priority: "Every row should carry a band". By its definition ("two implementations of one underlying logic") it is P1, or P4 if it is only cleanup (MINOR).
     - Its "The row still pins `on_side`" is false (`onside` mutant).
     - Its open question is partly answerable now: 3 rows need the closed form.

## Findings
- MINOR (test gap): the framed meet in `rates_on` (inj.rs:18556) is pinned by no row. `framedonly` survives, and the docs at inj.rs:18772 ("Red with the centred form off") and 18805 ("with the centred form off, the apex control is not signed") are now false. DEMONSTRATED.
- MINOR (test gap): the meridian row (50524) no longer distinguishes `on_side`'s closed form from `centred`. DEMONSTRATED (`onside`).
- MINOR (doc/claim): the PR body says only the geom row kills the leg mutant; 12 topo fast rows and 2 sweep rows do. DEMONSTRATED.
- MINOR (doc/claim): the filed row is unbanded, and its premise "the row still pins on_side" is falsified. The rates-row title overclaims.
- NOTE (doc/claim): the "spline readers keep the world path" wording is inexact for `tied_read` and `plane_side`, which now meet the world centred form.
- NOTE (test gap): the flat-cone witness and `a_turned_carrier_read_along_its_axis_is_tight…` are both n ∥ axis, so they pass every rate-corrupting mutant. Correctness rests on the geom fuzz and the pre-existing topo rows.
- NOTE: the brief's claim-2 premise (a meet with the world reading) does not describe the tree.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5 and Q7. Q6 partly (the filed row and the deviations). Q8 not met: injective.rs is 69,556 lines, and I read about 1,900 of them.
- **S1** `injective.rs:3593` against `:3566` and `:3646` — **sure**.
  - The Affine chain rule for Φ_xx/Φ_xy/Φ_yy is now spelled three times: `jet_on` (Φ_xy), `along_twice_on` (Φ_ww) and `Presented::jet_along` (all three, plus Φ_x/Φ_y).
  - No sentence admits the copy. The `transpose` mutant shows the copies drift independently: 21 rows catch it here, but nothing ties the three together.
  - This is the "fix mints a fresh instance" shape.
- **S2** `along.rs:79-116` against `surfaces.rs:1224-1294` and `revolved_jet` (surfaces.rs:722) — **likely**.
  - It is a third copy of each analytic kind's jet closed forms, after `eval` and `jet`, which surfaces.rs already admits are two copies guarded bitwise. This copy is not disclosed.
  - Its only drift guard is the fuzz, `gated_to!["crates/geom/src/curves/boxes.rs"]` (along.rs:135), so per PR it runs when along.rs or boxes.rs changes, not when surfaces.rs's `jet`, `revolved_jet`, frame.rs or azimuth.rs does (the nightly catches it within a day).
- **S3** `injective.rs:1988-1990, 2037, 18556, 19458` — **sure**. The typed `JetAlong { du, dv, duu, duv, dvv }` is flattened into a positional `[Interval; 5]` at the topo door. Readers then pick by slice pattern: `[_, _, xx, ..]`, `[.., yy]`, `[.., xy, _]`, `[mx, my, ..]`. All are correct today, but a swap compiles silently. Q7: I would have kept the struct.
- **S4** five sites — **sure**. On "one spelling", the answer is no. `rates_on` 18556, `curving` 1987, `cornered` 2036, sign_on's corner 19456 and `monotone` 23075 each hand-write their own "framed, else world" match. The world fallback has no single name.
  - After the change, injective reads a linear separator's rate at least six ways: `jet_along` (framed), `psi.rate` over the box, the world centred loop in `rates_on`, `psi.second`, `n.dot(fxy)`, and `rect_jet` dots in `monotone`.
- **S5** `injective.rs:18556-18560` against `:18572-18590` — **sure**. `rates_on` now holds two near-duplicate centred forms, the framed branch and the world loop. Its doc reconciles them ("met with the same centred form"): Q2's "two spellings of one rule" tell.
- **S6** `injective.rs:18772, 18805` — **sure**.
  - The docs "Red with the centred form off" and "with the centred form off, the apex control is not signed" are false at head: `framedonly` leaves both rows green.
  - The premise was invalidated by this PR and not swept (Q4).
  - Either the framed centred meet is unneeded, or no row needs it. The code may be right and the guard rotted, or the meet is dead weight; I cannot tell which.
- **S7** `along.rs:28-46` — **likely**. The doc gives the revolved shape `R(u)·f(v) + z·g(v)` but no per-kind f and g. Checking cone, sphere, torus and spindle against it means re-deriving each from `Surface::jet` by hand. Nothing states that each arm is `jet` with the legs dotted, the one sentence that would make it checkable. The spindle's singular behaviour (a reach of 0 at the apexes) is not mentioned.
- **S8** `injective.rs:3593` and `Cache` (3349) — **likely**.
  - The world jet is cached once per presentation. The framed jet is recomputed, trig included, at every call: twice per `rates_on`, and again over the same p.x × p.y by curving, cornered and the corner sine.
  - The PR attributes the tour slowdowns to trig, untraced.
- **S9** `injective.rs:2612-2617, 2627` — **likely**. `tied_read`'s doc still says the face leaves "along `f`, the chart's derivative … ([`Presented::leaving`])". The rate now comes from `rate_on`, and `f` survives only as a norm divisor. The same holds for `sign_on`'s `departs` and corner: the numerator is framed, the divisor `|Φ_w|`/`|Φ_xy|` is world, and so the sine's magnitude stays pose-dependent (the rates row's residue).
- **S10** `injective.rs:50524` — **sure**. The meridian row's name and doc ("reads a plane through it off its closed form") claim a subject the row no longer isolates.
- **S11** `clearance.rs:14063` — **likely**. `ask(1.5)` asserts `Some(Ok(_))`. A wrong side passes; only a sign that cannot be read fails. The truth is Positive.
- **S12** `along.rs:246` — **unsure**. The fuzz's slack is an absolute 1e-12, far above rounding. A loss of outward rounding (a miss of a few ulps) passes; it is monotone in the wrong direction for "certified". My probe uses zero-slack interval disjointness and also passed.
- **S13** `along.rs:275` — **sure** (Q3). `a_turned_carrier_read_along_its_axis_is_tight…` is n ∥ axis, so it is green under leg, legr, cossin and ends. It pins tightness at one configuration only. The sweep witness `a_flat_cone_on_its_base_holds_in_every_pose` is green under all 8 rate mutants.
- **S14** `along.rs:48` — **unsure**. The API takes `n` at Interval but the cell as `(f64, f64)` pairs, while `Surface::jet` takes Interval cells. That is a second cell vocabulary on `Surface<Interval>` beside `rect_jet`'s. Reverse orientation is accepted silently for u and sorted for v: two conventions in one signature.
- **S15** `work/embed/the-framed-centred-form-may-subsume-…md` — **sure** (Q6). No band and no cost. The question it files has a cheap measurement (the `onside` mutant: 3 rows need the closed form), which it says was "not read".
- **S16** `along.rs:13` `JetAlong` beside `SurfaceJet` — **unsure** (Q1). It is a parallel jet type, a dotted `SurfaceJet` without its point, with its own field names. It may want to be `SurfaceJet::dot(n)`'s output type.
- **S17** class note. S1, S4 and S5 are one class: the framed reading was added beside the world reading at each site rather than behind one door. Sweep the other world-rate readers (the residue list in claim 2) when they move.

## Spec deviations
- **Reported by the author:** the leg mutant not killed at body level; cos/sin not run at body level; the tour slowdown untraced.
- **Not reported:**
  - the world reading is replaced, not met;
  - the spline-chart behaviour of `tied_read`/`plane_side` changed;
  - the filed row is unbanded;
  - the two "red with the centred form off" docs are now false.

## Rubric
- **Idiom/structure 3:** a sound, small geom door, but a third chain-rule copy, positional `[Interval; 5]` and five hand-spelled fallbacks.
- **Test quality 3:** the geom fuzz is strong and kills every jet_along mutant. The body witness is mutant-blind, the framed meet is unpinned, and the moved meridian row lost its subject.
- **Doc/comment honesty 3:** the closed forms are documented by shape, not per kind. Two stale "red with" docs; the PR body's mutant account and the filed row's premise are wrong.

## Executed vs read
- **Executed:** my geom fuzz ×4 seeds; 10 env-switched mutants over geom along, topo `injective::`/`clearance::` (837 rows) and the sweep flat-cone row (8 mutants); the lens truth probe; the tipped half-body probe (cone in full; ball 27 and torus 28 readings before their 900 s caps) and its leg mutant; fast sets at head and base; flat-cone timings; the tour walk at head and base.
- **Not concluded:** the body-level cossin/ends/transpose/framedonly runs on my tipped probe hit a 100 s cap with no output.
- **Read:** along.rs in full; the injective.rs diff hunks and about 1,900 lines around them (curving/cornered, Presented, tied_read, Psi, rates_on…meet, on_side, sign_on, plane_side, monotone, the rates_on rows); the clearance lens rows; the sweep diff; all row files; azimuth.rs; ArcWindow; the surfaces.rs jet arms. Not read: the rest of injective.rs (~67k lines).
- **Wall clock:** about 2 h 45 min (10:41–13:25 UTC), most of it builds: three dev builds of geom/topo/sweep in the gate profile, two release tour builds.
