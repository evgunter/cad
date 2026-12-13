Review: PR 9203 (three feet on a carrier are one foot and one admission), frozen head d4ec31e27, unit diff 331a833e0..d4ec31e27

**Verdict: NOT-MERGEABLE-AS-IS.** One row the PR turns red at ε = 1e-12, on an in-box carrier (F1). The f64 bracket is not an enclosure at shallow feet (F2). Five of the new reach allowances are unpinned (F3). No CI ran at this head: the PR conflicts with main, so there is no merge ref, and run 49163061647 is the "merge ref" failure, with no gate run. The PR body's "the gate runs the rest" is therefore false at this head.

Review rows are on branch `scalar/review-one-foot-X` (<commit>): `crates/geom/src/curves/one_foot/review_rows.rs`. `review_the_f64_bracket_holds_the_exact_shallow_foot` is red at head.

## Findings

**F1 MAJOR, DEMONSTRATED. A row red at ε=1e-12, caused by this PR, in the session box.**
- `geom-brep curve_face::rows::a_vertex_in_the_band_of_a_thin_ellipse_is_on_it`: ellipse 1000×1 m centred near the origin, vertex 0.5·zero off it.
  - Head: `Escalated(curve_carrier_gap, margin 1.405e-12)` at ratio 1000, t=1.3 (`rows.rs:299`).
  - Base 331a833e0, same ε: PASS.
  - Cause: `Foot::on_carrier` now reads gap + reach (`on_carrier.rs:291`). The bracket is at least 2 ulps of (1+|t|) ≈ 8.9e-16 in t, times a speed sup of ≤1000 m, ≈ 9e-13 m: about 0.9 of the zero.
  - Repro: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run --profile ci -p geom-brep -E 'test(=curve_face::rows::a_vertex_in_the_band_of_a_thin_ellipse_is_on_it)'`
- This falsifies the body's "no reading at the band moves" and "reach ≈ 1e-15 m on the suites' carriers" at ε=1e-12. The arc-held refusals are not only an out-of-box phenomenon.
- Same mechanism at default ε (probe `review_a_fast_in_box_spline_and_its_reach`): an in-box cubic spanning 900 m, the carrier's own exact points.
  - domain [0,1]: On, reach 5.7e-13
  - domain [0,1e-3]: reach 5.7e-10
  - domain [0,1e-4]: refused in band (`curve_carrier_gap`)
- Root of it: the bracket's floor is set by ulp(1+|t|) in the parameter, not by the carrier's metres.
- Separately, NOT this PR: `topo replace_face::spline_corner::a_corner_root_inside_the_carrier_is_admitted_through_the_crossing_door` is red at 1e-12 at head AND at base 331a833e0 (`reach.along() < 1e-6·zero` fails, 1.1e-16). It belongs to 9200.

**F2 MAJOR (per the brief's rule), DEMONSTRATED. At f64 the proved bracket does not hold the exact foot at a shallow root.**
- `one_foot.rs:226` proves `sign_of(residual(a)*residual(b))`, the f64 sign of rounded residuals. It is not posed against the rounding reach ("Float rounding"), which repeats 9147's shallow-crossing defect.
- Exact oracles (by symmetry the foot is t=0); probe `review_shallow_feet_against_exact`:

  | Carrier | Point | Reach claimed | Exact foot outside the bracket by |
  |---|---|---|---|
  | ellipse 2×1 at (1000,1000) | centre of curvature of the vertex | 4.4e-16 m | 2.56e-5 = **25 649 bands** |
  | same ellipse | same, at X=1 | | 1 460 bands |
  | same ellipse | near-double foot, 1e-6 past the cusp | | 21.6 bands |
  | unit circle at (1000,1000) | 1e-6 m from the centre | | 28 bands |
  | unit circle at (1000,1000) | 1e-8 m from the centre | | 1 374 bands |
  | r=400 circle at (1000,1000) | 1 mm from the centre | | 20 bands |

  The Interval search holds 0 in every case.
- At Interval each end's sign is an enclosure proof (the jet is evaluated at an exact point place; the product is decided on the enclosure): sound.
- Reach today: latent. Every storing reader first needs the gap in the zero or within ε, where g′≈−|C′|² is steep. 3 000 random on-carrier ellipse feet across the box (semi-axes up to 1e3, offsets ≤1e-9) put the f64 bracket 0 bands off the Interval bracket (`review_on_carrier_feet_f64_against_interval`).
- But the `Encloses` contract the type joins the ROSTER under is false at f64. The PR's own row tests the near-tangent case only at the origin, where rounding is least (`rows.rs:91`).
- The same unposed f64 sign decides `curve_foot_held_end` (`one_foot.rs:208/211`).

**F3 MINOR (unpinned guarantees), DEMONSTRATED.** These mutants, applied together, keep geom+geom-brep+topo+sweep at 10 768/10 768 green (default ε):
- the window without along+reach (`pair_section.rs:4031`)
- `foot_along` without reach (`:3935`)
- `within_span` without along (`:4121`, and the `+ along` on the past reach)
- `gap_within_eps_along` forced to `gap_within_eps` (`replace_face.rs:4745`)
- an unadmitted seed read as reach 0 (`Held::Seed => Some(0.0)`, `on_carrier.rs`)

Other mutants:
- Halve `Enclosed::length`: red (the PR's one_foot row and `arc_held_rows::a_circle_in_the_plane_crossing_the_arc_meets_it`).
- Drop reach from `Foot::on_carrier`: red, but only in arc_held stress rows at out-of-box semi-axes. No geom row pins it.
- Dual tangent → 0: red (`a_dual_foot_is_its_bases_bit_for_bit`).
- Held end without its proof: red only on the revalue opaque count (`a_clamped_carrier_foot_is_the_held_end_knot`, 1→0), no answer row.
- No bisection, and bracket accepted unproved: red (the PR's row).
- `FlatSlope` (`one_foot.rs:443-444`) is reached by no row (by inspection).

**F4 MINOR, BY-INSPECTION. The PR row's "mutant" cannot exercise the code.** `rows.rs:158` narrows the returned bracket by ZERO/speed at each end. For any bracket under two bands wide (every case here), lo+n > hi, so "holds no exact foot" is true by arithmetic. It is an assertion on a derived interval, not a mutant of the search.

**F5 MINOR, BY-INSPECTION. Deviations disclosed but not scheduled.** No issue file under `work/` is in the 50-file diff. Two are unscheduled:
- "Owed if a reader needs uniqueness" (sign change, not monotone).
- "Owed: they could read it when a carrier this fast reaches them" (Span::read/place, re_ask_on_pair, must_carry_over_edge, set_edge_curve, tangent_piece, join.rs).

F1 shows that "fast" is already in-box at 1e-12. The table also misses two readers the row names: `sector_face.rs spline_normal` and `pcurves/tier3.rs decide_at`.

**F6 NOTE, DEMONSTRATED. The Dual64 tangent is right on a curved carrier.**
- Ellipse 3×2 with the point off it: q.x varied gives dual −0.2828373749270, central FD −0.2828373749653. Centre x varied gives +0.28283737493 against FD +0.28283737497. The value bits equal f64's (`review_dual_tangent_on_an_ellipse_against_finite_differences`).
- I could not build a Dual<Interval> ellipse: mapping its frame into the lane trips `rigid_motion.rs:1745`'s debug_assert, a test-construction limit.
- On DL1: at Dual<Interval> the tangent is −g_p/g′ enclosed at the one admitted number, not an enclosure of d(root)/dp over the bracket. DUAL-DESIGN DL1 says Dual<Interval> carries "derivative enclosures" for E7 pruning, and this does not enclose the derivative of any member's own root. It is the same quantity `StoresCrossing` documents (`store.rs:188-191`), so it is consistent but is not DL1's quantity. Owed a ruling or a hull evaluation.

**F7 NOTE, DEMONSTRATED. The bounds ripple.** Replacing all 91 `geom::StoresFoot` bounds in the topo and sweep diff with `geom_brep::ScalarLanes`, `cargo check -p topo -p sweep --tests` fails only at `ring_path/spline_wall.rs:265`, `V: StoresFoot` on the value channel, where `ScalarLanes` gives only `Value: StoresFoot`. Every other caller already holds `ScalarLanes`. Downstream crates (editor-core, verbs) were not checked. Keeping the least bound is defensible. No current instantiation is lost by the Region/Paths/Legs headers (the tree compiles); in principle they drop `Sym<T>` for non-`CertifiedBounds` T, and nested duals.

## Claims
1. **Falsified at f64** (F2): unposed rounded signs; up to 25 649 bands off in the box. Held at Interval.
2. **Held** (inspection).
   - Conic: windowed speed + accel·reach.
   - Spiric: `spiric_window_rate_bounds`.
   - NURBS: the whole carrier's Bernstein sup, not a sample.
   - Rational at f64: round-to-nearest, as the carrier_speed docs disclose.
   - `seeded_foot` uses the whole-carrier sup (looser).
   - Rounded up correctly (`one_foot.rs:276`). Halving it goes red.
3. **Partly held.**
   - Termination is bounded: 32 Gauss–Newton steps × 16 halvings, 48 doublings to about 2^47 ulps (≈0.03·(1+|t|) half-width), 64 bisections.
   - The bracket proves an odd count; bisection may land on a local maximum where Gauss–Newton stalls exactly (seed at a stationary far point, step 0).
   - The seed-choice row still asserts the same two answers (t≈0.9 from 0.85; t<0.3 with gap>0.5 from 0.0) and pins the choice.
   - I did not construct a doubling that swallows a second root.
4. **Held, with caveats.** The proof is sound at Interval. At f64 it is subject to F2. At a dual the end carries its own model tangent. "Nothing to admit" is right for the value, but the decision that the foot is the end is an f64 place decision. Pinned only by the revalue count.
5. **Partly held.**
   - Value bits: held.
   - Tangent: held against FD on an ellipse (F6).
   - `FlatSlope` on a straddle: correct by inspection, unpinned.
   - Zero tangent: none minted.
   - Dual<Interval>: see F6.
6. **Held by inspection, every direction and unit**: gap+reach; window−moved−along−reach>0; |a|/fall+reach; end_gap∓along; ε−gap∓along. But five are unpinned (F3), and `gap_within_eps_along` drops the ladder's non-finite rule (style S3).
7. **Not settled.** I built no two-candidate disagreement. The premise "reach is ulps along" fails in-box at 1e-12 (F1), so rows are owed. Missing from the table: sector_face `spline_normal`, tier3 `decide_at`.
8. Re-run at head:
   - Default ε: geom, geom-core, geom-brep, topo, sweep 13 073/13 073; editor-core + step-import 3 790/3 790; pncad-py 1 079 OK (2 slow skipped).
   - 1e-6: 13 073/13 073.
   - 1e-12: 2 red: F1 (this PR) and the corner-root row (pre-existing at base).
   - The numbers asserted by the moved rows hold (green); I did not re-measure them beyond that.
   - "No everyday body moved": held at default ε and 1e-6, falsified at 1e-12.
9. Mutants as in F3. The PR's in-row mutant is vacuous (F4).
10. See F7.
11. **Partly held.** Same shape and sealing. Differences:
    - Dual bounds: Foot needs `B: Decide<Value=B>`; Crossing does not.
    - Sym: Foot needs `Certifies`; Crossing needs `Certifies + CertifiedBounds`.
    - Signatures: Foot takes two jets; Crossing takes carrier/surface and builds its views.
    - The Crossing dual refuses `SplineFace` as NotBuilt.
    - The probe feature wiring is right (geom-brep/probe → geom/probe; topo/probe → geom-brep/probe).
12. One hit in the sweep's blind spot: `curve_pair/polish.rs:97,101`, a projected Gauss–Newton foot step `(a(s1)−pb)·db/|db|²` inside `pair_held`. It is a place owed to places-held-at-t…, not a stored foot.

## Style
Questions exercised: Q1–Q8 (Q8: on_carrier.rs end to end).

- **S1 (Q1, sure).** The search and admit glue is spelled three times: `on_carrier.rs:703` settle, `pair_section.rs:3976` polished, `certify.rs:3155` seeded_foot. Each has its own `place`/`speed_hi`/`jet`/`base` closures, with different speed bounds (window sup against the whole carrier's) and different `End` mappings.
- **S2 (Q1, sure).** Five shapes of "a value and what holds it": `Held{Model,Admitted,Seed}`, `SplineFootAt`, `OnCarrier::On{reach}`, `FootSearch`, `CarrierFoot{t,along,clamped,place}`, beside geom-brep's `Candidates{Model,Within}`.
- **S3 (Q1, likely).** `gap_within_eps_along` (`replace_face.rs:4745`) is a third spelling beside `gap_within_eps` and `bound_within_eps`. It calls `decide_reported` directly and skips `ladder::decided`'s non-finite rule, so an infinite gap reads definite past ε, not Blocked.
- **S4 (Q1, sure).** The `StoresFoot`/`StoresCrossing` dual lifts are near-copies (held, slope, decide, refuse) under two row names.
- **S5 (Q5, sure).** Stale docs in `on_carrier.rs`:
  - module docs lines 17–63 and 100 still describe Gauss–Newton polish, "each polish iterate is a point", "the parameter … encloses nothing";
  - `On.t`'s doc says "certified by a gap in the band's zero";
  - `foot_within`/`held` docs say "polished";
  - the row `curve_foot_polish` (`:1049`) names a function that is gone.
- **S6 (Q3, likely).** `a_hairpin_closer_than_the_band_certifies_on_at_either_branch` now asserts only `On{..}` at Interval: no branch, no reach. The Interval half cannot go red on what changed.
- **S7 (Q3, sure).** F4, and the near-tangent case placed at the origin, which excludes the failing mode.
- **S8 (Q6, sure).** F5: deferrals with no schedule; the "ulps along" measurement has no guard.
- **S9 (Q7, unsure).** The bracket's floor is in parameter ulps of 1+|t|. A floor scaled to the carrier's metres, or a proof that the first ulp bracket already holds, would avoid F1.

## Executed
- Head and base builds.
- The four suites at three ε.
- editor-core, step-import, pncad-py at head.
- `scripts/run-gates.sh` (GATE_BASE=331a833e0): all OK.
- Base at 1e-12 for the two red rows.
- 11 mutants (targeted), plus the 5 survivors together over the full suites.
- Probes as above.

Not run: the tour/wild demos, clippy, the slow set, pncad-py at base (head was green).
