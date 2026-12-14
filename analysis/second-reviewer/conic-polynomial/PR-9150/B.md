Report, PR 9150 @ c05cdcbfb4. Attribution stripped: the lane's own review branch, its probe head and its scratch path are replaced by placeholders, the other lane's branch name by "the other review lane's branch", and the title's lane label is removed; nothing else is changed.

# Review — PR #9150 at FROZEN head c05cdcbfb4 (full review)

**Verdict: APPROVE-WITH-FIXES**, conditional on a hosted green that does not exist yet. CI run 49160608311 on c05cdcbfb4 was **cancelled**: the slow set was cancelled by the concurrency group and reads as failure, and "gate ok" was cancelled too. Lint and test(kernel) are green. The PR head has since moved to 686f5108; I reviewed c05 only. I found no wrong answer. The bounds I could falsify all held against an exact oracle. The fixes are about coverage and accounting.

Probes: branch `<own review branch>` @ `<sha>`. They are `crates/geom/src/curves/conic/review_probe{,_rows}.rs`, `review_bits.rs`, a probe fn appended to `in_band_sweep.rs`, and `analysis/<own scratch>/` (mutant script plus every output). None of them is a suite row as committed.

## Findings

**MAJOR-1 — the anchor-formed half-angle constant (decision 4, the PR's headline choice) is pinned by no row.** DEMONSTRATED, sure. At `polynomial.rs` `half_angle_about`, I replaced `kappa_sigma(held, anchor)` with the re-based `(cos(anchor) − k_c, sin(anchor) − k_s)`. `polynomial_rows` stays green. The cause: `the_half_angle_coefficients_are_the_value_about_the_anchor` tolerates `1e-12·poly.sup()`. On its 1e6 arc carrier the turn sup is about 4e12 m², so the slack is about 4 m², which no re-base at that size can exceed. This is a silent coverage gap on exactly what the PR says it fixes. I did not check whether some geom-brep row kills this mutant.

**MINOR-2 — claim 9's mutant claim FALLS: 11 of 20 mutants are killed.** DEMONSTRATED, sure. Command: `analysis/<own scratch>/run.py` (`cargo test -p geom --lib polynomial_rows` per mutant). Besides MAJOR-1, these survive:
- the jet's sin/cos ulp charge dropped
- `range_over` with its value bound unwidened
- `derivative_over` without the half-width on its sups, and without it on its rates
- `noise` without its evaluation charge
- `height`'s `|plain − running|` term dropped
- `derivative_bound` without its Bernstein slack
- `extremes_rounded` without its coefficient bounds

Every survivor *shrinks* a bound, so the rows go red only on a wrong value, never on a bound that has degraded (style Q3). `a_range_holds_the_window`'s `fourth_over <= fourth_bound` is vacuous, because `derivative_over` returns `.min(derivative_bound)`.

**MINOR-3 — 27 new production charge sites (`polynomial.rs prod 27 re-pose,far-centre`) are not scheduled anywhere.** BY-INSPECTION, likely. The gate header says every prod row "is scheduled by `work/oneround/site-rounding-charges-owed-a-re-posing.md`, which lists its file". `polynomial.rs` is not in it; `grep polynomial` there finds nothing. Net production sites: +27 in polynomial.rs, +1 implicit, +1 pose, −4 conic_quadric.

**MINOR-4 — the noise numbers in the PR body are stale.** DEMONSTRATED, sure. I ran the radius family (7 radii × 3 poses) at ε 1e-9 on head and on merge-base 4a7c2e654.
- Head's whole-turn noise reads a uniform **1.85–1.88×** main's.
- At ρ=1500 it reads **1.48e-8 on this head**; the PR says 3.7e-8, presumably the value before the fix pass. On main it is 7.99e-9.
- The 1500 pose moves from "in the gap" to "past the gap", so moving the witness to 700 is justified.
- **All 21 door answers are bit-identical** head vs main, including the worst-root offsets. Three are a refusal on both sides. No answer was lost on this family.

**MINOR-5 — centre-held zero-lane roots probably change bits.** BY-INSPECTION, likely. `lane_first_as` now always sets `posed: Some(first)`. On a centre-held conic, `harmonic_roots_as` therefore takes `ConicPoly::roots_from` → `crest_roots(crest(), …)` instead of `Azimuth(sin,cos).near(middle) ± half_chord`. That is a different expression, so claim 8's "a centre-held conic's roots are unchanged in bits" likely FALLS for an ellipse, wall or cone on the lane. `sphere_first` keeps `None`, so the circle×sphere path is unchanged. Not probed.

**NOTE-6 — `split_second`'s `rest` sits on its bound.** DEMONSTRATED (ratio at the edge) plus BY-INSPECTION.
- At θ₀+π the remainder reaches `rest + F1-bounds` to 3 digits (ratio printed 1.000, never above 1).
- `errors` charges `c20.error + c02.error`, but not the rounding of the subtraction `c20 − c02` or of `rest`'s own f64 sum. That leaves a possible u-relative under-charge exactly where the bound is attained. unsure.
- Elsewhere the arc `rest` is loose: `|κσ|` is bounded by `ks·ss = 2` against a true 1.299, and the terms are maximised separately. Least observed max-remainder/rest is 0.20. This feeds `lane_noise`, which decides the zero lane.

**NOTE-7 — `Position::height`'s bound at a point is 16.8 u·a (circle) and 11.8 u·a (centre ellipse) against an actual error ≤ 0.9 u·a.** Arc-held reads 0.8–1.7 u·a. DEMONSTRATED (`probe_height_bound_scale`), sure. By inspection, most of it is the skew term's own `4u·mag` on `dot_hi` and on `defect`, about 8 u·a per coefficient on a frame already square to rounding. That contradicts the doc's "charged only that". It feeds the cone form through `height.square()`.

**NOTE-8 — the brief is wrong on claim 1.** `Position::point_at` differs from `Circle::point_at` in **224 of 420** samples. The PR claims bit-equality for ellipses only, and the doc says so.

**NOTE-9 — readings with no bound.** `split_second`'s `A₂` is decided bare (`Margin::of(second)`, as on main). `half_angle_about`'s coefficients carry no bound, and the ladder decides `lead` on them. `extent` is unbounded, the same as `Height::extent` on main. None of these is new in this PR.

**NOTE-10 — no stacked-PR workaround found.** I did not read the stacked PRs, so I have nothing to name.

## Claims
1. HOLDS for ellipses (0/2940 bit mismatches, centre- and arc-held, a up to 1e9, all four phases). FALLS for circles as the brief words it (NOTE-8). Opacity holds by inspection, though `pair()` publishes the first-degree pair. `Conic::point_at` is untouched.
2. HOLDS. Exact dyadic oracle of the stored numbers, the scalar's sin/cos taken as exact; a from 1e-2 to 1e9; centre- and arc-held at all 4 phases; 12 polynomials from degree 1 to 4.
   - jet: 0 fails, worst 0.44 of the bound.
   - Interval: 0 misses in 40,320 readings.
   - `range_over`, `derivative_over(1..4)`, `range_over_turn`, `derivative_bound`: 0 fails. The circles' `derivative_bound` reaches 1.000, an attained sup held only by its slack.
   - "never only by accident" is UNTESTED beyond that.
3. Formation at the anchor holds by inspection but is unpinned (MAJOR-1). Table (a) UNTESTED: main's rotated harmonics are deleted. The `split_second` identity HOLDS: every stored phase is an exact unit pair (`Held` doc and `restatements`/`quarter_turned_where`), and the pointwise remainder probe holds.
4. HOLDS. 210 digests are identical main vs head, over at, slope, swing, extremes, extent, crest, roots and roots_from, at f64 and Interval, centre- and arc-held, 4 phases.
5. The door-record diff is UNTESTED (not re-taken: cost). The slit row is green at ε 1e-12, 1e-9 and 1e-6.
6. Partly. No double charge found: formation and evaluation are distinct charges. But the meter is 1.86× looser, the "3.7e-8" figure FALLS, and no answer was lost on the family (MINOR-4).
7. Mixed. The coefficients' running arithmetic replaces main's `rounding_charge(terms)`, i.e. moved and finer-grained. New deciding margins: `extremes_rounded`'s 8u (zero lane), the skew charge (the cone through height²), the sin/cos ulp in the jet (subdivision), and `noise`'s 16u on values (ladder meter). Charge doors in geom are not a new class (conic.rs already held 12 far-centre sites) but they grew, unscheduled (MINOR-3).
8. Anchor posing holds by inspection, UNTESTED by probe. "Centre-held unchanged" likely FALLS (MINOR-5).
9. Census: lint is green on c05 (it holds the census step); I did not run the census locally. The `#[expect]`s removed sit on the deleted functions: HOLDS by diff. SITES 58→56 not verified. The mutant sweep FALLS (MINOR-2).
10. Sound: 0 fails against the exact oracle, flat charge gone. No double count with the jet's trig ulp, which charges κ and σ and not the coefficients. Loose 18–20× on centre-held (NOTE-7).
11. HOLDS at leans 0–32u on two frame families (a third base frame is not admitted), a from 1 to 1e9, circle, centre ellipse and arc. The worst reaches 1.000 of the bound at 28u, i.e. exactly the measured skew.
   - **Production can mint such a frame**: STEP import admits a stated frame bit for bit through `check_rigid` (`step-import/src/entities.rs:656`), and `topo::transform` admits motions the same way.
   - The skew term is the first-order Gram defect that `along`'s `(â×n)×â` creates. Reading `(u·n, v·n)` directly from the stated basis would make it drop out.
12. HOLDS. The arc `rest` fix is present (the `split-mean` mutant is killed), and pointwise, extremes, `noise`, `terms` and the majorant all hold at every phase. `lane_noise` was not falsified; see NOTE-6.
13. HOLDS by inspection for this PR: sphere and wall were already `(|·|²−r²)/2r` on main, and no distance reading moves to a squared one here. That regression is poly-sweep's.
14. (a) HOLDS: `chart_incidence::a_near_rim…` and `topo boxes::tests` green at 1e-12, 58/58 across three ε.
    (b) The pin is present, and the row is green at 1e-12, 1e-9 and 1e-6. The exact value's distance from ε is UNTESTED.
    (c) HOLDS: seed 0xbc168ac50543a2b0 at 1e-12 gives the same "Miss on 2 true roots" on merge-base 4a7c2e654.
15. The verdict-diff re-take is UNTESTED. ε 1e-6: the touched rows I ran are green, and CI test(kernel) is green on c05. Merge: nothing was lost from the `geom` `lib.rs`/`curves.rs` re-exports (`Centre` from main, `ConicPoly`/`Position` from the branch).

## Style (Q1, Q2, Q3, Q4, Q6, Q7, Q8 exercised)
- **Q1/Q7 — `ConicPoly` carries two shapes behind one name.** likely. `at`, `extremes`, `extent`, `roots`, `swing` and `pair` read only c00, c10 and c01 on a polynomial of any degree, so `at(θ)` and `value_at(θ)` silently disagree at degree ≥ 2. Nothing stops a reader calling `extremes()` on a degree-2 form.
- **Q1 — `FirstHarmonic` now holds the phase twice.** likely. `cos_part`/`sin_part`/`phase_noise` beside `posed: Option<ConicPoly>`, and the two arms read different ones.
- **Q1 — `transcendental` (2u·|x|) is written twice.** sure. Once in `conic.rs`, once as a new copy in `implicit.rs`.
- **Q1/fix-mints-defect — the whole-turn readings re-derive the centre form.** likely. `harmonics()` expands to cos kθ, so `range_over_turn`, `sup`, `derivative_bound` and the cone's `near`/`far` read it back. The doc admits that the constant "gathers terms of the semi-axes' size". The cone's floor reads its lower end.
- **Q7 — `LadderForm::Poly::quartic_about` truncates silently at degree > 2.** sure. Degree ≤ 2 holds by convention only.
- **Q3 — `polynomial_rows` checks values, not bounds** (MINOR-2). sure.
- **Q2 — `height` and `skew_along` carry a long justification for charging measured skew** where a direct `u·n` reading would remove it. unsure.
- **Q8:** read `polynomial.rs` (911 lines) end to end.

## Ran
- An exact-dyadic BigInt oracle in Rust (release): about 2M jet readings at f64, 40k at Interval, plus ranges, turn bounds, split and skew.
- A main/head bit-digest differential (210 cases).
- The radius noise family on head and on merge-base.
- A 20-mutant sweep.
- Targeted rows at ε 1e-12, 1e-9 and 1e-6: geom-brep lib, geom-brep `all`, topo lib.

Not checked: claim 5's re-take, table (a), the exact margin of 14(b), the census locally, geom-brep-wide kills of the survivors, and claim 8 by probe. Process: I briefly armed one Monitor waiter and then stopped it. One detached job chained two cargo runs. I did not read the other review lane's branch.