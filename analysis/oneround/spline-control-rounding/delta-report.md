# Delta read: PR 7652, the fix pass W1–W11, frozen head `2b423481f`

Reviewer lane, ONEROUND. Brief: `analysis/oneround/spline-control-rounding/delta-brief.md` at `965d34ac0`.
My first read: `analysis/oneround/spline-control-rounding/review-report.md` at `4c720727b`, on this branch.
This branch has merged the frozen head (`b6189cbbb`); my probes from the first read now run against it.

## Verdict: APPROVE

Every MAJOR and MINOR from my first read is closed on the tree, by execution:

- **The rosters.** geom-core's roster passes. geom-brep's roster, topo's roster and `predicate_name_coverage` give the same red lines as the merged main, compared as sets.
- **The rounded-half split.** My restriction probe now drifts 0.60 of the cell's bound, against 1.19 before. 120,001 knot triples whose ratio rounds to 0.5 all hold.
- **`at_middle`.** None of 0.7 M random brackets compared exactly (ulp-wide, binade-straddling, zero-straddling) exceeds its bound, and 1 M more compared by float ratio reach at most 1.0. One constructed zero-straddling bracket exceeds it by 1e-300 (N1).
- **The outward box.** Its row is pinned, and the mutant that rounds the widening to nearest goes red on it.
- **The weight-sign row.** It goes red on positivity dropped (runtime weight `−1`).
- **The bits.** A hash over 200,000 steps and 3,000 `Tracked` chains is the same on `3f6705a42` and `2b423481f`.
- **The moved decisions.** The decision differential reproduces the lane's 7 moved tests at the default ε, and the sequences confirm the lane's directions. At 1e-12, two more move with unchanged multisets, also toward refusing (D5, N6).

The merge `d6acec874` keeps main's values everywhere: the readers' values are bit-identical, and its only change of bound is right. It also makes main's two value-only readers compute a bound they discard (MINOR-1). That finding does not block the merge. Neither do the NOTEs.

## MAJOR

None.

## MINOR

**MINOR-1. The merge makes main's two value-only readers compute a bound none of them reads.** BY-INSPECTION, sure (geom-brep's equivalent mutant: D7).

- Main called `Cut::of(chart, about, false)` (`curve_face/line_patch.rs`) and `refined(knots, row, false)` (`curve_face/composite/walk.rs`). The `false` meant "no rounding carried": walk.rs's module doc says its rows are real numbers "with no rounding charged or padded (DESIGN `[simple.conditioned]`)".
- The merge drops the flag ("`Tracked` charges by witness"). At `f64`, both readers now carry a `Tracked` shadow through every insertion, halving and restriction, then read `.value()` only.
- So the bound is dead data:
  - geom-brep's `Cell::restricted` is read only by `line_patch.rs:429`;
  - the lane's own `gb_restrict_exact_half` mutant survives as equivalent;
  - nothing in the type says a walk carries a bound nobody will read.
- walk.rs goes further: it builds rows of rounded products (`g.dot(e[k]) * w`) and declares them `Tracked::exact` (`walk.rs:332`). That is a false bound, harmless only because it is unread.
- The bare-rounding gate now lists `composite/walk.rs prod 1 re-pose`, which presents a site that charges nothing as a formula owed a re-posing.
- Which it is: dead data, not a missing reader. By its design, line × patch decides on values ("the cut's own inequality, which no tolerance governs"). What would hold that is a walk without a shadow: main's flag, a type parameter, or `Tracked` at a scalar that carries none. A row cannot hold it.
- I did not measure the cost.

## NOTE

- **N1. `at_middle` loses its own `u·|end − mid|` charge to the sum's rounding where `end − mid` is inexact.** DEMONSTRATED, sure, negligible.
  - Example: `[−1e-300, 1]`, middle `0.5`. Then `fl(lo − mid) = −0.5` and `0.5 + u·0.5` rounds back to `0.5`, so the member `−1e-300` is `1e-300` past the bound.
  - It is the module's first-order contract, every `charged` sum carrying it alike. 0 of 400,000 ulp-wide or binade-straddling brackets and 0 of 300,000 random zero-straddling brackets exceed.
- **N2. `Tracked::placed(value, rounding)` is public, and its `rounding`'s value is ignored.**
  - A caller can state a rounding it did not earn (`Rounded::exact` for a ratio). It can also pair a bound with a different number (`placed(T::from_computed(0.3), Rounded::exact(0.5))` is representable), and nothing checks `rounding.value` against `value`'s channel.
  - `Tracked::exact` and `Rounded::exact` already take the caller's word the same way, and walk.rs uses that (MINOR-1).
  - BY-INSPECTION, sure. The mutant `placed` dropping the rounding: see D7.
- **N3. The rosters' new forwarder is listed as `FORWARDS`, though geom-core's roster already has the label for it.** BY-INSPECTION, sure.
  - `running.rs: dehomogenized: name` is listed as `FORWARDS`. The label `CROSS_CRATE` ("a public forwarder whose callers are in other crates, whose rosters declare it a carrier and read their literals", `crates/geom-core/tests/recourse_roster.rs:72`) is exactly this case, and `ladder.rs: data_beneath_sum: straddle` uses it.
  - So "a name forwarded across the crate boundary is read at the call, in the caller's crate" is the roster's existing convention, not a new one, and it is stated there. The pass used a less precise label for it.
  - topo's `EXCEPTIONS` entry for `spline_trim_weight` under `BOOLEAN` is the list's documented home for a name under no door prefix.
- **N4. `Rounded::outward_ends` is a second spelling of outward rounding.** BY-INSPECTION, likely.
  - It is `next_down`/`next_up` of a nearest-rounded end. `Interval`'s own arithmetic is the home's directed rounding.
  - It widens by one ulp even where the subtraction was exact. That is sound, and costs an ulp.
- **N5. The PR body is stale in two sentences.** Sure.
  - "The choice binds nothing outside the two files beyond additions to `geom_core::running`": the merge carried `Tracked` into `line_patch.rs` and `composite/walk.rs`.
  - "`Tracked` holds no arithmetic of its own": `at_middle` sums and maxes bounds itself (`running.rs:496`, `self.shadow.error + reach(hi).max(reach(lo))`), though each reach goes through `Sub` and `magnitude`.

- **N6. W6's account at 1e-12 misses two moved tests.** DEMONSTRATED, sure.
  - The multiset comparison cannot see a decision that moves while its test's multiset stays the same. At 1e-12 that happens in `a_meetings_chart_point_is_placed_on_its_own_sheet` and `a_point_within_the_band_of_the_trim_is_never_given_a_side` (D5).
  - Both moves go toward refusing, and no verdict changed. This is the same blind spot as the first pass's index alignment, mirrored: an order-blind instrument hides a reordering.
  - The lane also says the 4 `validate` tests are noise without showing it; two base runs of my own show it.

## The D items

**D1, the merge `d6acec874`.** I read the merge's diff against both parents for every file it conflicted in (`spline_incidence.rs`, `line_patch.rs`, `composite/walk.rs`, `mutants.rs`, the rosters, the TSV):

- `Control = [Tracked<T>; 4]`, `pub(crate)`. The unit's type, made `pub(crate)` as main needed.
- `Cut::of` and `refined` lose `track`.
  - Main tracked only `Net::of`'s cut, at `Witness::Inexact`. `Tracked` charges exactly there, so nothing main tracked is now uncharged.
  - Main left the two readers untracked. They now compute an unread bound, charged once, never twice: new behaviour (MINOR-1).
- `Fraction::At(Rounded<f64>)` built only by `restricted` with `Rounded::ratio`: the unit's behaviour.
- `Half` and `ThreeEighths` as exact literals: new.
  - Main charged 3/8 as a ratio, both `dt = 3u·t` and the product. `0.375 = 3·2⁻³` is exact in `f64` and `T::from_f64` holds it exactly, so `e_t = 0` is right. 0.375 is not a power of two, so the product is still charged.
  - Every reader of a `Fraction` blends through `split_at`, which charges `Tracked::step`. `line_patch.rs`'s `cut()` reads the fraction's value only, for the rectangle.
- Readers read `.value()`, and main's `point_rounding` is dropped. Main's readers passed `track = false`, so they read zero bounds and charged nothing with them. Nobody needs to charge them now.
- `mutants.rs`: main's 59 less `spline-bound-undercut` and `spline-product-uncharged`. Both are gone, with no hook left anywhere in the tree (`git grep`).
- The values of both readers are bit-identical to main's, since `Tracked::step`'s value is `T::homogeneous_step`.

**D2, W1.** Executed on the head and on `85c1878f5`, the main the head last merged, not main's later tip `05056a4a`:

- geom-core: passes on both.
- geom-brep, topo and `predicate_name_coverage`: red on both, with **identical** sets of panic lines (13 = 13; `diff` empty).
- No line names `dehomogenized` or a weight name.
- Convention and label: N3.

**D3, W2.**

- No `== 0.5` remains. My sweep, `(==|!=) *0\.(5|25|375|125)\b`, `power_of_two`, `to_bits() &`, `fract() == 0`, over `running.rs`, `spline_trim.rs`, `spline_region.rs`, `spline_incidence.rs`, `line_patch.rs` and `walk.rs`, finds one charge decided by a value: `step`'s `power_of_two(t.value)`. That is right, because exactness of the product is a fact about the value. The four `float_cmp` allows read domain lengths or control points, not charges.
- Knot triples: 120,001 triples whose ratio rounds to exactly 0.5 (one is the row's adversarial triple), two random cells each, mirrored in exact arithmetic. Worst drift 0.44 of the cell's bound on the head; 0.88 with the old exact half in the same draw.
- My Rust row `review_a_restriction_at_a_ratio_rounded_to_the_half_holds_its_drift` gives 0.60 on the head, against 1.19 on `3f6705a42`.
- `placed`: N2.
- The place step at the split is the `from-computed-sites` gate's intent, not a way round it. The gate admits "the place step a place-taking evaluator keeps private" (header), and both splits are listed `place-step` with that reason (`from-computed-sites.tsv:49,106`). A public `Tracked::computed` would have been a `from_computed` door outside `solved`.

**D4, W3 and W4.**

- `at_middle`: N1, otherwise holds.
- The box row (`a_pieces_box_sides_round_outward`) calls `Piece::bbox` with no tolerance in it, so it goes red on the nearest-rounding mutant at every ε (D7).
- `outward_ends`: N4.
- The floors' argument holds where it is acted on:
  - geom-brep `Net::floor` reads `(gap − read − cut).max(0)`, and topo `Patch::floor` reads `Margin::of(gap − read).less_floored(cut)`.
  - `gap ≤ |q − c| + reach`, and `read` is 16u of twice `reach + |q − c| + |c|`, so `u·|gap|` and the difference's rounding fit with room.
  - The root sum's rounding is `u·cut`, with `cut = O(u)`.
  - Both readers' bounds state themselves first order ("a first-order rounding estimate, the `f64` lane's contract", spline_incidence module docs; `cut_rounding`). Their decisions are `Margin` measurements under `decide`.

**D5, W6, by decision.**

- Instrument: one logging line at `k_stats::classify_quoting` (test, name, class), never committed. The head and `85c1878f5` (the main merged at `2b423481f`) ran the geom-brep + topo `ci` profile at the default ε and at 1e-12, with `CAD_FUZZ_SEED=12345`.
- Default ε: 57.06 M records on base and 58.35 M on head. Of the difference, 1.293 M are the new weight names (`spline_trim_weight` 794,616, `pcurve_spline_chart_weight` 498,694).
- Comparing multisets per test and name, the weight names left out, **33** tests differ, against the lane's 11.
  - **7** are the lane's spline rows.
  - **25** differ between two runs of the base itself, so they are noise. My logger writes a line non-atomically, and multithreaded rows (`props_*` decisions in census, tier3, r2 and the cone-apex rows) merge lines. The 4 `validate` proptests are among these 25: the lane's "noise" is assumed in its body and shown here by execution.
  - **1** (`boolean::node_probe_rows::a_piece_of_the_subtraction_built_by_hand_is_a_finished_body`) agrees on two base runs but differs between two head runs (43 against 39 plus a merged line in `props_chart_junction_closed`). It is noise of the same kind.
- In order, with the weight names filtered out, the first moved decision per test:

  | test | decision | base → head | counts (base → head) |
  |---|---|---|---|
  | `a_hairpin_carriers_upper_foot_is_out_of_a_lower_half_face` | #6908 `spline_trim_clear` | Positive → Ind | Pos 4315→4326, Zero 6285→6297, Ind 1491→1490 |
  | `r1_the_hairpin_door_point_is_not_out` | #3362 | Positive → Ind | Pos 3971→3982 |
  | `a_query_on_a_far_trim_curve_along_v_is_given_no_side` | #2657 | Positive → Ind | Pos 1809→1806 |
  | `a_query_on_a_wide_interval_trim_image_is_given_no_side` | #2966 | Positive → Ind | Pos 1790→1796 |
  | `a_lamina_through_a_trimmed_spline_face_crosses_it` | #610 | head reads two more `spline_trim_clear` Zero where base went on to the carrier | Zero 40→52, Pos 38→40 |
  | `an_interior_cell_of_a_trimmed_spline_face_reads_inside` | #2256 | the same | Zero 56→58 |
  | `a_point_on_a_far_rational_sheet_is_not_read_off_its_carrier` | #939 `bool_spline_region_carrier` | Zero → Ind | Pos 1910→1902, Zero 1490→1480, Ind 2→4 |

- **Which way.** Every first move is toward refusing or toward more work:
  - a Positive (piece clear) becomes Ind (Near);
  - a Zero (not clear) is a halving, so "read more Zero" is a walk that halves more before it clears. That Zero is acted on only as "halve again". A Zero where a Positive stood would be toward refusing, not accepting.
- **The multisets cut the other way.** Four tests gain Positives (+11, +11, +2, +6), so the claim "nothing moved toward accepting" cannot be read off the multiset diff. It holds of each test's first moved decision, after which the walks diverge. It is confirmed only by the sequences and by the unchanged test verdicts (each row asserts its query's side).
- **Cause.** The head's box contains the base's: outward rounding, plus `at_middle`'s larger reach at the Interval lane. The far-sheet floor rose because the cut shrank (the exemption).
- **The exact power-of-two product at that site.** `Patch::quartered`'s `½` and `Fraction::Half` are normal; `d·½` underflows only for `|d| < 2⁻¹⁰²¹`. The exemption reads `t`, never a weight, so "a power of two only by value" cannot enter except through a ratio that rounds to one. There the product is still exact, and `e_t` is charged by `Rounded::ratio`.
- I did not compute the true gap of the four pieces whose clear moved.
- **At 1e-12.** Records are 65.55 M on base and 67.30 M on head; the weight names account for 1.744 M of the difference.

- **By multiset**, the same 7 spline tests move as at the default ε, with the same first moves: Positive→Ind at #10187 (hairpin) and #6171 (`r1`); the lamina and interior rows read extra not-clear Zeros; the far sheet goes Zero→Ind at #939.
- The 33 other tests that differ are `props_*`, `carrier_*`, `interval_*` and similar decisions in the same multithreaded families the default-ε reruns showed to be my logger's noise. Six of them carry fused test names, from interleaved writes. I did not rerun them at 1e-12.
- **By sequence**, two more spline rows move at 1e-12 with their multisets unchanged, so the lane's multiset comparison cannot see them:
  - `a_meetings_chart_point_is_placed_on_its_own_sheet` (#519);
  - `a_point_within_the_band_of_the_trim_is_never_given_a_side` (#493 and #701).
- In each, a piece's `spline_trim_clear` moves Positive → Ind, toward refusing. Two decisions later the head reads a Positive where base read Ind. That is not the same piece: once its clear is withdrawn, the head halves it, and the next decision is the half's, where base's was the next piece. The walks stay the same length.
- So the lane's "the same 11 at both ε" is right of multisets, and the moved set at 1e-12 is 9 spline tests, not 7 (N6). Every first move is still toward refusing.
- The sequence check covers only the spline-region and clearance-window rows. At the default ε it finds exactly the lane's 7.

**D6, W8.**

- `Tracked`'s impl spells no arithmetic on a bound except `at_middle`'s `+`/`max` (N5). Its `h[c].value / w` is the value's own operation. There is no `EPSILON` or `ulp` in it.
- The hand-spelled twin of the ratio in the row is gone (`Rounded::ratio`).
- Bits, executed with `crates/geom-core/tests/review_bits_probe.rs`: a hash of every value and bound over 200,000 `Rounded::step` calls (`t` as halves, uniform, powers of two `2^±30`, and carrying `e_t`) and 3,000 `Tracked<f64>` chains (construction, ratio and half steps, 30 levels, `dehomogenized`). It reads `37e84e3292d466ef` on `3f6705a42` and on `2b423481f`.

**D7, the fix pass's mutants**, re-planted on the frozen head. Rows: `running|spline_incidence|spline_region|spline_trim|line_patch|trim`, `ci` profile.

Each mutant ran against 127 `ci` rows. The baseline on the frozen head is 126 of 127; its one red, main's `a_trimmable_cones_generator_rung_is_levered_over_its_balls_run`, matches the filter on "trim" and is left out below.

| mutant | red (besides main's) |
|---|---|
| topo `restricted` takes the exact half when its ratio rounds to 0.5 | `a_restriction_at_a_ratio_rounded_to_the_half_holds_its_drift` |
| `at_middle` back to `rounding + (hi − lo)·½` | `at_middle_holds_every_member_of_its_bracket` |
| the box's widening rounded to nearest (`lower_end`/`upper_end`) | `a_pieces_box_sides_round_outward` |
| `Piece::bbox`'s positive-weight test dropped | `a_piece_with_a_weight_not_positive_has_no_box` |
| geom-brep `Cell::restricted` takes the exact half | none: **survives**, as the lane says |
| **mine**: `Tracked::placed` drops its rounding (`Rounded::exact(rounding.value)`) | `a_restriction_at_a_ratio_rounded_to_the_half_holds_its_drift` only |

- The surviving mutant is dead data rather than a missing reader (MINOR-1). A row cannot hold it, because nothing reads that bound; only a walk without a shadow can.
- My `placed` mutant shows each split's ratio charge is pinned by one row in the `ci` profile, in topo only. The site drift row that judges at the true ratio did not go red on it within `ci`.

**D8.**

- `a_piece_with_a_weight_not_positive_has_no_box` goes red on positivity dropped through the weight `−1`. The `0` case is uninformative: `0/0` is not finite, and `bbox` refuses before the sign test.
- The W9 docs say what the code does: `step`'s normal-and-no-underflow, its first order and where it shows; `Rounded::ratio`'s assumption; the module doc names `Tracked`; `dehomogenized`'s magnitude guard.
- My N1/N2 probes are the rows `a_steps_bound_reads_zero_where_every_first_order_share_vanishes` and `a_power_of_two_step_into_the_subnormals_is_not_charged`.
- The filed row (`work/oneround/rounded-error-fields-are-read-by-hand-outside-the-home.md`) says what I measured: the six sites, the pattern and its blind spot. Its "58 hits on main" against my 59 is a different tree.
- The body's per-W sections are true of the tree, except two stale sentences (N5). Its W6 matches my differential: the same 7 tests and the same first moves.

**D9, what I ran on the frozen head.**

- The geom-core + geom-brep + topo `ci` profile:
  - 1e-6: 8,397/8,398;
  - 1e-12: 8,396/8,398 (the one tagged slow passed).
  - The reds are `solid_contain::partial_rows::a_trimmable_cones_generator_rung_is_levered_over_its_balls_run` (both ε) and `pcurve_cache::ruling_reading_rows::a_true_ruling_keeps_the_closed_form_on_both_nappes` (1e-12). Both are main's and filed (`work/green/main-red-the-trimmable-cones-…`, `work/green/main-red-a-true-rulings-pinned-escalation-window-is-missed-at-1e-12.md`).
- The decision run's `ci` at default ε fails only the first of those, on both trees.
- `demos/tour` and `demos/wild` `cargo build`: exit 0, and their lockfiles unchanged. The public surface only gained items: `Rounded::ratio`, `outward_ends`, `Tracked::placed`.
- Rosters: D2.
- Not run by me:
  - the lint job (the lane ran it on the final head; the merges since my first read change only the files above);
  - sweep, step-import and editor-core;
  - mesh `--features budget`;
  - python;
  - the slow set.

## Style

Exercised: Q1 (`Tracked`/`Rounded` parallel doors: closed by W8, one arithmetic; `outward_ends` N4), Q3 (can the fix pass's rows go red: D7, D8), Q4 (who cited the old premise: walk.rs's "no rounding charged", MINOR-1; the roster's `CROSS_CRATE`, N3), Q5 (the body: N5), Q6 (the deviation that the slow set's base side ran only the head's reds and capped rows was ruled by the orchestrator, not scheduled here), Q7 (`placed`'s free pairing, N2). Q8: `running.rs` is now 1,176 lines, more than half of it tests; I read it end to end again.

- S1. MINOR-1 is the stance's trap in a new shape. Closing "one logic written twice" moved main's opt-out flag into the type, so every reader now carries what one reader needs. Sure.
- S2. Three public constructors take the caller's word: `exact`, `ratio`, `placed`. A ratio formed in `Rounded::ratio` from `(a, b, c, d)` would be the one statement no caller could get wrong; now `ratio(t)` takes `t` already formed. Likely.

### Ratings (the unit as it stands)

- **Idiom and structure: 4/5.** One arithmetic, and `Tracked` is a shadow of `Rounded`. Minus one for the bound carried through walks that never read it (MINOR-1).
- **Test quality: 4/5.** Every finding of mine is a row that goes red on its mutant, and the site row now judges at the true ratio. Minus one for geom-brep's restriction and both splice walks: no row reads their bound, because no reader does.
- **Doc and comment honesty: 4/5.** The W9 docs are true. Two body sentences are stale (N5), and walk.rs's TSV row is labelled `re-pose` for a site that charges nothing.

## What I executed and what I only read

Executed:

- the `ci` runs above;
- the rosters on head and base;
- the decision differential, both trees, default ε and 1e-12, plus two base reruns of the 26 noisy tests and two head reruns of one;
- the bits probe on both trees;
- my first-read probes, now green on the head (three geom-core rows and the topo restriction row);
- Python `Fraction` probes: `at_middle` over 0.7 M brackets compared exactly and 1 M by float ratio, plus constructed ones; the 120,001 knot triples;
- the D7 mutants;
- the demos builds.

Only read: the merge's diff against both parents, the rows named above, the gate headers, the PR body.

No helper agents were used.
