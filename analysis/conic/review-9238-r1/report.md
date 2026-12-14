# Review of PR 9238 (`conic/chart-focal`) at frozen head `ae351966a2`, base `conic/chart-image` 27a3f31dff

**Verdict: NOT-MERGEABLE-AS-IS.** Three MAJORs, each narrow. The lemma's identity and the ladder's verdicts hold; the lemma's arithmetic under-reads near a parabola, the cone lane checks no channel kind, and one mesh row is red on the head.

Probes, oracles and raw output: branch `conic/review-9238`, `analysis/conic/review-9238-r1/` (README there). Nothing is proposed as a suite row as it stands; the fix pass may want rows from M1 and M2's probes.

## MAJOR

**M1. The lemma's envelope reads below the true miss near a parabola, and `f64` certificates at ε 1e-12 are wrong.** `crates/geom-brep/src/pcurve_cache.rs:9333`, `root = (1 − β²)/(1 + β²)`, the cancelling form of `q`, two lines above the comment that `1 − e` is formed "with no cancellation near a parabola" (9335). DEMONSTRATED, sure.
- Oracle: mine, 50 digits (80 for the wrong certificates), every stored double read from its bits. It reproduces the lane's table to the digit.
- Production mint, production image, public `PcurveCache::certify`, arcs within 12–410 m of the apex. With `CAD_FUZZ_SEED=0x9238`, 300,000 near-parabolic sections give 14 certificates whose true miss is past ε. Worst: trial N104579, `a = 3.2e8`, true 1.576e-12 against a certified envelope 4.41e-13. An unpinned 30,000 gave 2 more (1.108e-12 and 1.231e-12, confirmed at 80 digits and 2001 stations).
- In that 30,000: 2,090 of 18,508 certificates carry an envelope below the true miss. 31 rows had envelope < ε < true; check 3 escalated 29 of them and 2 were certified.
- In a wider fuzz (25,685 cases, both ε): of 12,317 in-box rows with an `Along` slant, 1,107 read below the truth, 60 of them by 64 to 834 `u` of the arc's scale, the largest 11.4 ε.
- Cause isolated: with `q` as `(1 − β)(1 + β)/(1 + β²)` (a test-only switch, one line), every one of those rows is within 3.5 `u` of the arc's scale, 58 certificates read below truth instead of 2,090, and none of the 822 suspect certificates would have been issued.
- This is the re-posing rule of "Float rounding" broken at the one site the PR re-posed its neighbour. The lemma's doc ("beside the vertex every term is at the arc's own scale") is false by up to 1,100 `u` as built.
- At `Interval` the enclosure covers it; this is an `f64` defect.

**M2. A cone `FocalSection` checks neither the kind nor the degree of its second channel, and certifies a wrong image at `Interval`.** `pcurve_cache.rs:9348` (`slope` matches `Channel::Free` alone), `:9265` (`channel_jet`), and no `check_channels` on the focal lane (`run_focal_section_checks`, 8998; `check_channels` is called by the harmonic lane only). DEMONSTRATED, sure. New with this PR: on the base the slant was four numbers.
- `Channel::Angle { phase, winding: 1 }` on a real section's image, span `m ± w`: the lemma reads 7e-16 to 1.1e-15; the true miss is `w − sin w`, 2.1e-5 m at `w = 0.05`, 4.5e-3 at 0.3, 0.159 at 1. At `Interval` it is **CERTIFIED**, envelope 1.6e-14 to 2.4e-14, at both ε. At `f64` check 3 refuses; at `Interval` check 3 does not run.
- `Channel::Along` of degree two (the true slant plus `k·(1 − cos(t − m))²`): certified at `Interval` at ε 1e-9 with a true miss of 1.2 ε and 1.3 ε. At `k = 1` the lemma reads 9.97e-3 against 1.31e-2.
- `Channel`'s and `HeightAlong`'s docs say a row of another degree is refused at certification. Claim 3 falls on this.

**M3. `mesh::all reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice` is red on the head and green on the base.** DEMONSTRATED, sure. Head: `[554, 362]` against the pinned `[554, 358]`, locally and in hosted `test (app)` and `mesh budget meter` (run 49209430604). Base 27a3f31dff: passes locally. The row splits a needle cone by a tilted plane, so its lattice reads the image this PR changes. The lane's suites did not include `mesh`, though the diff edits `crates/mesh`. I did not judge whether 362 is a right count.

## MINOR

- **m1. Hosted `lint` is red on the head** on the PR's own files: ruff fails `analysis/conic/chart-focal/cone_oracle.py` and `image_oracle.py` (13 errors; 24 more in the base's `review-9152-r1`). The job stops there, so clippy, the gates and the census never ran hosted on this head; "all 74 gates green" is local only. DEMONSTRATED (job 151386000153), sure.
- **m2. No row can see an under-read of the `Along` spelling near a parabola, the PR's subject.** BY-INSPECTION plus M1, sure.
  - The ladder row asserts certification, which an under-reading envelope passes more easily, and a refusal `30 ε` off (`a_far_sections…rs:478`), which also counts an image refusal. Its expected verdicts are a hand table (`:467`).
  - The fuzz restates every slant as `Free` before moving it (`envelope_lemma_fuzz.rs:2202`), draws no near-parabola (tilt 0.02 to 0.8 of the range), no span under 0.1 rad, no apex past ±3, and forgives `64 u` of a scale that includes the centre (`:1007`).
- **m3. Unsound mutants survive the lane's kill set** (the 40 rows, fuzz at effort 3, both ε). DEMONSTRATED, sure.
  - Drop `|D″|·bend` in the scalar `first_degree_sup` (9253): survives both ε.
  - Unclamp its `reach` (9255) or its `bend` (9256): each survives both ε.
  - Drop its `|D′|·reach`: killed at 1e-9 by the seed-varying fuzz alone, survives at 1e-12.
  - Halving the width and the vector twin's unclamped reach are killed by that fuzz alone.
  - Not unsound, also surviving: `cos E − 1` as `cos − 1` (the re-posing at 9342 is pinned by nothing), the lever without `A` (9202, disclosed in the doc), the Free jet without `l` (see the note on the slope charge), the mint's `e` in centre form at 1e-9 (killed at 1e-12).
- **m4. The unit's row does not exist.** The PR body and the dispatch name `work/conic/the-cone-sections-focal-image-is-stated-from-the-stored-curve.md`; no file of that name is on the head or any fetched ref. The nearest row, `work/conic/the-cone-sections-chart-image-and-its-kin-are-stated-from-the-conics-centre.md:19`, still lists `derive_class_zero`'s focal image as a centre reader and says the pcert row stays open. Also stale: `work/conic/a-conics-points-are-restated-in-centre-form-outside-its-evaluator.md:27`, `work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md:80,166`, `work/oneround/the-section-table-admits-a-curve-on-its-resolution.md:255`. Sure.
- **m5. "Every head certificate's envelope is at or above the true miss" is true of the 58 table rows and false in general** (M1). The "tightest margin" is not the tightest: at 1e9 off, δ 1e-7, the envelope clears the truth by 1.7e-17 (1e-9 relative). Sure.

## NOTE

- **Flat cones (claim 5).** Of 1,009 certified asks over α 1.3 to 1.57, heights 1e-3 to 1e3, leans 0.02 to 0.999, 273 read above 32 `u`. At the row's own α 1.55: up to 50.7 `u` (height 0.01, lean 0.8). At α 1.57: 1,115 `u`. The row calls 32 a measured figure for three poses, which is what it is. Sure.
- **The slope charge is the whole term.** `(|cos α| + |sin α|)·|l|·w` bounds `l·s` entire, not only `l·(s − sin s)`, so a free slope is charged in full on top of the jets' `l·sin s`. Sound and loose; the doc says "the difference". Likely.
- **Out of box:** one certificate at ε 1e-12 with true 1.73 ε against 0.46 ε, on an arc reaching 7.4 km from the apex (2 `u` of that scale). Rounding at a scale no 1e-12 run admits.
- `pcurve_cache.rs:9190` keeps the same cancelling `root` for the torus arm. Inherited; a Villarceau `β` is far from ±1 unless `r → R`. Unsure it matters.

## Claims

1. **HOLDS**, with one correction. Slant `Along`, vertex `point_at(phase)`, `β` from `1 − r_v·ra/|ra|²`, Villarceau `Free` unchanged: by inspection. Census re-taken with clippy `--force-warn` on the head's `geom-brep` lib: `pcurve_cache.rs` 6, `closed_bound.rs` 3 (lines 467, 484, 546); libm scopes 6 and 2 by count of attributes. Of `closed_bound`'s two new reads, 467 (cone) is the same datum as the old fields, the slant's centre-form constant, formed by another chain (`centre_constant` of the height polynomial, not the derived centre's height), so not bit-identical. 484 (torus) reads a `Free` channel's stated numbers and no centre; `stated()` would be ungated, so the pin counts one read that is none.
2. **Identity HOLDS** (20,000 draws at 50 digits, worst 5e-50 relative). **Each split's bound FALLS** at `f64` (M1): alone, the own split read 64+ `u` low in 4 rows and the mean in 2, of the first batch's 2,300 `Along` rows; the generic fuzz (600 non-sections, `O(1)` misses) has none below.
3. **Charge HOLDS** (sound, see note). **"Nothing else first-degree by assumption" FALLS** (M2).
4. **Ladder HOLDS**: every verdict and oracle number reproduces at both ε; no false refusal and no wrong certificate on the ladder. Off the ladder, M1. The 4e-4 margin is the lemma's triangle slack (`|D′|·sin w` and the bend term), not a charge; it is 32 `u` of the arc, the same order as the envelope's own rounding, so on such rows the right side is kept by the last digits.
5. **FALLS** beyond the fixture (note).
6. **HOLDS** for the seven named (M1 mutant at 1e-12 only, as the body says). Survivors: m3.
7. A `Free` cone slant reaches a decision only through the public door with a hand-built image: the mints are `derive_class_zero` (`Along`) and `torus_oblique_circle`; `map` and `map_scalar` keep the kind; no importer builds one. It is a second spelling with one risk: at `f64` the lemma reads a centre-form slant at the centre's rounding (true 2.1e-12 against an envelope of 5.6e-18 at `a = 1.2e4`), and only check 3 stands behind it. With the scale of its coefficients counted, no Free row read more than 4 `u` low. The same missing check as M2.
8. Morse sweep: **passed** on the head, 1283 s. Filtered slow set at 1e-12 (188): 182 reached, the library's 121 and all 61 of the integration binary's, which pass; 6 library rows not reached (`props::quad::trimmed`'s long rows among them, named in `results/slow_filtered_1e-12_unreached.txt`). Reds: `projected::a_carrier_on_its_chart_pinned_where_the_frame_cost_refuses` and `node_rows::a_node_is_listed_and_carried_to_at_every_scale`, both red on 27a3f31dff at 1e-12 and green there at the default ε (run by me). Not this PR's. The fast set: hosted `test (kernel)` and `slow set` are green; `test (app)` is red on M3 alone.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 in part. Q8 not done: `pcurve_cache.rs` is 15.5k lines and I read its touched regions and the focal lane, not the file.

- **Q1, sure.** `pcurve_cache.rs:9253` `first_degree_sup` is a scalar copy of `first_degree_sup_vec` (6936), with its own doc and its own clamps. The survivors of m3 all live in the copy. A scalar is a vector's one-dimensional case.
- **Q1, sure.** One slant has three spellings on a cone: `Along` (check 4), its centre form through `Channel::coefficients` (`closed_bound.rs:467`), and `Free` (every perturbing row). They are not two spellings of one reading: the lemma and the closed-image lane now read the same section at different roundings.
- **Q1, likely.** `β → (e, q)` is formed twice, at 9188–9190 and 9331–9335, and only the second has the re-posed `1 − e`; neither has a re-posed `q`. The "less of two splits" is not a copy of the family's `local.min(turn)`: it is a new min, over `A`, on top of it.
- **Q1, sure.** `crates/mesh/src/memo.rs:1263` copies the three-arm channel key from 1153 and says so ("as the harmonic image keys one"). Where else: any other reader that matches all three `Channel` arms.
- **Q2, sure.** `pcurve_cache.rs:9334`, the no-cancellation comment, sits over a line that cancels (M1).
- **Q2/Q4, sure.** `tests/pcurve_cone_section.rs:915–930` still says the envelopes read 52, 84 and 98 `u` and that the image "is still built from the derived centre", citing the row this PR closes, under a header that says 16, 21, 11.
- **Q4, sure.** `speed.rs:289` and `pcurve_cache.rs:9156–9160` ("the coefficient terms are full-period sups… that is the contract") describe the fields and the cone arm that are gone; the fuzz's doc still moves "any of its eight numbers".
- **Q5, sure.** `Channel`'s doc promises a refusal the focal lane does not make (M2).
- **Q3, sure.** As m2: the ladder's refusal half is vacuous at 1e6 off and ε 1e-12, where the unmoved section refuses too.
- **Q7, likely.** `focal_section_envelope`'s cone arm `return`s from inside a `let (k, x, y, a, b, l, outside) = match`, after the function has formed `ecc`, `root`, `st`, `ct` it will not use. `run_focal_section_checks:9041` still forms the carrier's centre-form harmonic for a cone and the lemma drops it.
- **Q7, likely.** `Channel::moved_along` (270) is forty lines of a 2×2 solve under `#[cfg(test)]` on a public type in the production file, and reads `centre_constant` to build `cos θ`; `with_coefficients` (409) carries a bare `#[allow(clippy::disallowed_methods)]` that raised a production file's libm-scope pin. I would keep both in a test-support module.
- **Q6, likely.** The open `Free` spelling is disclosed and unscheduled: the body leaves it "open rather than decided" with no row.

## What I ran

- Built the head (plus inert probe hooks); my own fuzz, 4 probes at both ε, about 360,000 cases; oracle on 56,000 of them.
- 33 mutants against the lane's 40 rows at both ε.
- Channel-kind probes at `f64` and `Interval`; 1,620 flat-cone asks.
- Census by clippy on `geom-brep`'s lib; `work.py lint` (ok).
- Morse sweep; the filtered slow set at 1e-12; the two reds and the mesh row on 27a3f31dff.
- Hosted check runs for the head, read with their logs.

Not checked: the fast set locally (hosted is the record); `topo` and `sweep` rows' four fixes beyond reading; the `Interval` lemma under the fuzz; whether a `Free` or `Angle` image can be stored by a session file.
