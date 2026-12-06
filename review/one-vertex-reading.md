# Review B: the one vertex reading (PR 8191, head `8f12d1527d`)

**Verdict: APPROVE-WITH-FIXES.** No constructed cell made the head certify a crossing. But two guards the same-side case's soundness rests on have no PR row: the lean's projection and the lean excess's band. Two join guards are also unpinned, and the `mhull` cover disclosure is false. The fixes are rows and texts; no reading changes.

Probes are rows `crease_rows::probe_*` on this branch (`crates/topo/src/injective.rs`, end of file). The mutants are in `review/mutants.patch`: the lane's `build-probe.patch` plus my `mraw mends mopp marmopen mbendabs mleanband`. It applies to this branch; run with `TMP_MUT=<names>`. Each of mine is described where it is used. Line numbers below are the head's.

## Claims

1. **The slice argument. UNSURE (likely holds; two gaps by inspection, MINOR-1).**
   - Term by term the code is what the doc says.
   - Step 2 (`opening`, `:1699`): the excess `(y.lean − x.lean)·toward` is decided `Positive` at `SELF_INTERSECTION_DEPARTURE_SIDE` (enclosure sign), then `parts` levers it at `tie.arm` past the band.
   - Step 3: the slopes at the place, levered at the arm, read `is_zero`.
   - Step 4: every arm pair's bend, strictly, as `Margin::sagitta` at the arm.
   - I re-derived the criterion. Two rays in the slice, offset `δ > 0` along `d`, both into `z < 0`, meet iff `lean_Y < lean_X` (each is a graph over depth). The order and the sign are right.
   - I found no cell where the premises hold and the faces meet.
2. **The curve as a tied side. HOLDS (sure for the checks; likely for the jets).**
   - `tied_curve` reads `Form::Harmonic` only and refuses `run`.
   - It checks `c.psi` at the band (`mpsi` red), decides the sine strictly, and `Trig::place` checks that the point is `q` at the band (`mplace` red).
   - The jets are `Trig::jets`, the image's own. A reversed or reparametrised edge changes `t`, not the image, and the bend formula is invariant under the run's direction.
   - Per arm: each arm is enclosed over its own `t`. At a span end it collapses to `Corner(c.t)`, where 8190 keeps a degenerate arm; the two are equivalent.
3. **The tie on the curve's conic. HOLDS (likely).**
   - A non-adjacent arc of the tie's conic is accepted. That is sound: it is the same point set through `v`, its jets are its own, and `on_its_tie` is an extra guard on a reading that is sound for any side on `ψ`.
   - `one_conic` compares by exact `one_value`, not to the band. So the lookalike with equal curvature to the band and the one off by one band are both refused (`mconic` reds the lookalike row). Exact is the safe choice: it can only refuse more.
   - The `one_curve_overlap` debt is not filed (MINOR-3).
4. **The same-side case. HOLDS in code; the projection is unpinned (MAJOR-1).**
   - `lean` is the designers' `h`: the leaving direction made square to the ray, then unit.
   - `probe_a_crossing_on_a_chart_skewed_along_the_ray_is_refused` builds a crossing: leans 0.5 and 0.2, the second face standing past along `+y`. The first face's chart is skewed `(x + 10y, y)` (the same plane). The head refuses it at skew 0 and at skew 10. With the raw cosine (`mraw`) it **certifies** at skew 10.
   - A bend against `toward` is refused, by step 4's sign alone (`probe_a_bend_alone_against_toward_is_refused`, the leans ordered for `toward`).
   - The projection's norm cannot be in band: `departing` decides `n·f ≠ 0` first, and `|h| ≥ |n·f|/|n|`. At skew 10⁹ the reading uses the projection (`probe_a_leaving_direction_along_the_ray_reads_its_projection`).
5. **The join. HOLDS (likely); two guards unpinned (MINOR-2).**
   - No non-G1 join reaches the branch end to end. A form with nothing past its span is handed to `through_of` as `stops`, and the branch requires `!stops && whole_turn`. That leaves harmonic and wall forms over a whole turn, which are closed by their form.
   - What remains is a corrupt lap: a harmonic chart with a linear term on a non-periodic axis. Its end tangents are parallel, so `join_smooth` passes it, though its ends differ. Only the body's end-at-vertex validation stops it (NOTE-1).
6. **The near misses. Mostly HOLDS; the lean band is missing (MAJOR-3).**
   - The wall bent toward the cap, and the leans crossing, mirrored and swapped: these are PR rows, red under `mside`.
   - The bend one band apart: a PR row.
   - The cap's own edge bent: no PR row has `bx ≠ 0`. My `probe_a_bend_against_toward_is_refused` covers the sign of `by − bx` with A and B swapped.
   - Leans one band apart: no row. `probe_leans_one_band_apart_read_by_their_true_order` refuses at 0.99 band and reads at 1.01.
7. **The guards and mutants. 12 of 12 red as tabled, each applied at its use site** (checked hunk by hunk).
   - The 45 pairs of the 10 lib mutants each red at least 2 PR rows (crease, tied and tie rows).
   - `marm` touches one of the arm's three use sites: the sagitta, not `parts` or `level`. My `marmopen` (the arm ×10³ in `parts`) reds only 8142's `an_opening_under_the_band_is_not_read_apart`.
   - **`mhull` is buildable, so the disclosure is false (MAJOR-2).** `probe_a_curve_over_a_wide_span_is_read_on_its_arms` reads a unit circle over `t ∈ ±0.9` on its arms, and refuses it under `mhull`.
   - Why: the run along the ray, `cos t`, keeps its sign, but the velocity across the ray, `sin t`, does not. Over the hull `−(g1·a)(g2·r)` encloses `[−sin²θ, sin²θ]`, so the bend's lower bound `cos 2θ` goes negative past π/4.
   - This is completeness, not soundness: the hull is a superset, so `mhull` never certifies wrongly.
8. **Downstream. UNSURE (likely safe; MINOR-4).**
   - The join corner short-circuits `sharing` (`:6955`).
   - It then reaches every reader of a past curve: `graph_of`'s graph separator (`:14236`), and `sign_on` through `past_read`.
   - `past_read`'s proof for a past curve "rests on [`continues`], checked in the reading" (`:12959`). For the join nothing checks `continues`; `join_smooth` stands in.
   - The argument still holds for a closed edge read over a turn and 1/32, centred on `v`. But the PR's "no other separator's choice changes" is not what the code does.
   - The census bounds the census, not the door. This is the 8189 class.
9. **Through sides: the code returns a reading, and a sound one.**
   - `probe_a_curved_side_through_the_vertex_is_read_by_the_through_arm`: a cylinder's circle at `v = 0`, as `Zero::Through`, against a plane corner across `ψ`.
   - `tied_side` reads bends `[0.9999, 1.00025]` on both arms, and `tied_parted` returns `true`, rightly.
   - A side is a chart line, so a curve presented as a Through side is either an iso-curve, which 8190's arm already reads with exact jets, or not presentable at all.
   - The P3 issue's "read by no arm" is wrong for the first case (MINOR-5).
10. **Nothing certifies that should not. HOLDS (sure, on the lane's files).** My re-tally of `build-census-*`:
    - before 2940/97/24/35/72, after 2981/97/2/19/72;
    - 38 moves, all refused → `Embedded`, in the PR's four groups;
    - the `Crosses` verdict text is identical, and no `Embedded` or `Crosses` ask moves;
    - 3 asks appear only after: the re-pinned row's asks 5–7;
    - on 8195's four tests the build equals `8195-arm-e2` ask for ask on 120, plus those 3;
    - the tour walk files are identical.
11. **The texts. Mostly HOLDS.**
    - The revert is whole in code: no `tied_for`, `relative_curvature`, `Tied::` or carrier text remains, and the levers go 347 → 349 for `crease_rows` only.
    - Stale: 8142's row doc at `:40382-84` ("the faces must leave the plane to opposite sides … red if the sides are not compared"). That row is now refused as a fold, with equal leans.
12. **CI. HOLDS.** Run 47593274178: kernel is red only on `a_cones_circle_legs_read_no_chart_frame_at_the_escalation` (its three ε rows). Every other job is green or skipped.

## Findings

- **MAJOR-1 (DEMONSTRATED): the lean's projection is load-bearing, and no row pins it.**
  - Under `mraw` (`lean` reading `f` unprojected, `:1893`) the skewed crossing certifies, and every PR row and `tied_rows` row stays green.
  - Every crease fixture's leaving direction is square to the ray. The PR body says the raw form gives a wrong sign, but pins none.
  - Owed: a skewed-chart row (the probe is one).
- **MAJOR-2 (DEMONSTRATED): the `mhull` cover disclosure is false**, the fifth false cover this sitting.
  - A red row exists, and the stated reason is wrong. What changes sign across the vertex is the velocity across the ray, as 8190's own doc says, not the run along it.
  - The effect is on completeness only.
  - Owed: the row, and the text at `a_curve_is_read_on_both_its_arms` corrected.
- **MAJOR-3 (DEMONSTRATED): the same-side opening's band has no near-miss row.**
  - `mleanband` makes the same-side opening ignore the band. It is green on every PR row and red only on my probe.
  - Designer A's owed list had "the lean one band each way"; the PR built the bend's alone.
- **MINOR-1 (BY-INSPECTION, unsure): two gaps in the same-side slice argument.**
  - (a) The argument needs a tied-side point in every slice a face reaches. The curve's arm behind the vertex faces a corner whose other side may run backward along the ray. Those slices hold the corner's face but no tied point, and step 4 encloses the corner's bend over its forward arm only. This is sound for a planar corner (each face is a graph over depth); for a curved one it is not shown.
  - (b) "Every direction either rectangle encloses" is `Φ_w` made square to `r`. That is the face's slice tangent only where `r` lies in the face's tangent plane. Elsewhere it is off by about `|f·r|/|f⊥|·bend·s`, which on a coarse cell nothing bounds by the lean excess.
- **MINOR-2 (DEMONSTRATED): the join's `e.ends == [v, v]` (`:8218`) and its "not opposed" test (`:8253`) are unpinned.** `mends` and `mopp` are green on every PR row and red on `probe_a_closed_edge_beside_the_vertex_is_no_join`. Designer A asked for a "beside, not through" row.
- **MINOR-3: the `one_conic` / `one_curve_overlap` unification is not filed.** It is only in the PR body and in `work/embedcorner/log.md:1455` on main. The two also differ in tolerance: one exact, one band-decided.
- **MINOR-4: claim 8.** The PR understates its coupling, and `past_read`'s proof cites a check that the join does not make (`:12959`).
- **MINOR-5: the P3 issue `a-tied-side-through-the-vertex-on-a-curve-is-read-by-no-arm` misframes its case** (claim 9), and cites no `file:line`.
- **NOTE-1:** `join_smooth`'s doc (`:8232-33`) infers C0 ("continued past its end is then its start") from G1, which does not give it.
- **NOTE-2:** the census "before" is this head with `mjoin,mnocurve,msameoff` switched off, not `two-shared-arcs`. So the revert's own effect is not measured separately. It is likely nil, since (i) never reached the base.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6 and Q7. Q8 only in part: I read `tied_apart` through `lean` whole, and the join path, but not the whole of the 42k-line file.

- **Q1, `:1891-95`.** `lean` re-spells `square_to` (`:12501`), the module's one home for "v less its part along an axis", in a different form (`normalize`, then subtract). One enclosure argument now has two homes. **sure.**
- **Q1, `:1843-85` against `:1779-828`.** `tied_curve` repeats `tied_side`'s tail with the jets swapped: the departing check, the slope, the bend formula and the `TiedSide` build. The bend formula is now written twice. **likely.**
- **Q1, `:6166-209`.** `Trig::place` re-writes `Presented::place`'s bisection, and says so ("as [`Presented::place`] finds a side's"). **sure.**
- **Q1.** `one_conic` (exact) and main's `one_curve_overlap` (band-decided) are one predicate in two tolerance vocabularies, and nothing decides which is right for which use. **likely.**
- **Q3.** The mutant table names `marm` "the tie's arm", but the mutant is at one of the arm's three use sites. A table row naming a guard should name its site. **sure.**
- **Q3.** `departing` decides the side of `ψ` with no band. So a face within a rounding of `ψ` flips between `opening`'s two forms. Both forms are continuous there, so I believe this is fine, but nothing states it. **unsure.**
- **Q7.** The criterion's boundary (a face leaving within `ψ`, lean ±1) is refused by `departing`. This is the log's class again, a sufficient condition coded as the definition; it fails closed. **likely.**
- **Q7.** `opening` decides which form applies, and `tied_parted` levers its result. The decision and its margin sit in two functions; one `match` on the form would read in one place. **unsure.**
- **Q5, `:1757-75`.** `tied_side`'s doc names a corner and a through side only, not the curve arm. Its census remark ("only the boss over a hole reaches a side through a tied vertex") was not re-checked by the PR, and not by me. **likely.**
- **Q6.** The five work files the PR adds or edits cite no `file:line`, which CLAUDE.md asks for. **sure.**
- **Q5.** The PR body's build section says "(i) is removed" without naming the 2026-12-04 adoption it reverses. The fork-log row does name it; the log's class rule asks the PR body to. **likely.**
- **Q6.** The PR's commits carry a `Co-Authored-By` trailer naming a model, which this program's review mechanics forbid. I did not check whether the lane's brief forbade it too. **unsure.**
