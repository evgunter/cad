# Delta confirm of PR 8777 at f4a4370abf (against my review at e2cb8fa6a6)

**Verdict: APPROVE-WITH-FIXES**, and the fixes are now two sentences, not code: one comment that misstates my measurement (D1) and one stale row doc (D2). MINOR 1 and MINOR 2 are closed. One row outside this PR went red in my full run on a random fuzz seed (D4): main's, not this PR's, and worth filing.

## Findings
**D1 — the new flip comment misquotes the measurement. BY-INSPECTION against my own logs, sure.** `planar.rs` `triangulate_chart`, the comment at the flip: "every such face measured went on to refuse `BoundaryBoundsNoRegion`". That is true only of the faces that read `None`. The ones that read `Clockwise` (20 of 3865 accepted frames at ε 1e-9 and reach 1e8; 463 of 18 303 at ε 1e-12 and reach 1e6) returned `Ok` with one triangle, flipped. The sentence sits directly after "the projection's rounding can undo it", which covers both. Either scope it to the loops that read no area or say what the clockwise ones did.

**D2 — the oracle row's doc still says "A written-down enumeration, no seed". BY-INSPECTION, sure.** `polygon_orientation_rows.rs` `every_family_reads_its_exact_sign_or_the_docs_none`: it now also extends the family with `scattered(2000)`, which is seeded, and its family list does not mention the scattered polygons.

**D3 — the scattered family catches one direction only at this seed. DEMONSTRATED, sure; a NOTE.** Under `4.0 → 1e-100` the oracle row with its 2000 scattered polygons stays green; only the written-out row reds. Under `4.0 → 1e100` both red. So the wrong-sign direction rests on the one written polygon, which is enough, but `scattered`'s doc ("a few in a hundred landing near the loss threshold") should not be read as covering both sides.

**D4 — a fuzz row of main's failed once in my full run. DEMONSTRATED, sure; not this PR's.** `geom-brep` `curve_face::conic_quadric::in_band_sweep::a_circle_of_radius_1500_places_its_roots_within_the_zero_band`: "1 wrong answers … ε 1e-12, depth -8.74758417952279e-4, g 5.678803372497672, b 4.712763206567: 2 certified, 4 true". It reproduces every time with `CAD_FUZZ_SEED=0x904a08fed16366a8 CAD_FUZZ_EFFORT=1` and passed three times on fresh seeds. The PR touches nothing under `curve_face`, and nothing there reads `PolygonOrientation`. I found no `work/green` record for it by name.

## Claims
1. **Held.** `4.0 → 1e-100`: `the_loss_threshold_reads_no_wrong_sign_and_no_needless_none` is red (14 of 15 pass). `4.0 → 1e100`: that row and the oracle row are red (13 of 15). Run on this head. See D3.
2. **Held.** `EXACT_FLOOR = -486`: `just_past_the_span_a_lost_residual_reads_none` is red at its final assertion (14 of 15). The row is my witness, with `oracle == Some(Clockwise)` and `!inside_the_span` asserted first.
3. **Held.** No `fn pow2`, no `from_bits`, no `<< 52` left in `polygon_orientation.rs`; the read and the rows both use `geom_core::pow2`. `LOSS_PER_POINT.to_bits()` equals the old expression's bits (asserted in a probe). The rows' own `parts` decoder remains, as recorded (S3).
4. **Held.** `exponent` by `libm::frexp` equals the old bit decoder on 4 204 291 positive finite inputs: every normal binade (fraction 0, 1, half, all ones, 2000 random each), every subnormal leading bit (alone, all ones below, 2000 random each), `MAX`, `MIN_POSITIVE` and the least subnormal. `libm` 0.2.16's `frexp` scales a subnormal by 2⁶⁴ exactly, read. My 635k-polygon probe passes on this head with the same counts as before: no wrong sign, no none inside the span, no none above the doc's bound.
5. **Held except D1.** The `LOSS_PER_POINT` comment now names nonadjacency and its arithmetic is right: sum within [top/2, 3·top/2]; |top| > 4B gives sum > 2B; twice-area > 7B gives top > 4B; 7B < 8B = n·2⁻¹⁵⁴⁴·2⁹⁵². The module doc carries the qualifier, `of_polygon`'s doc lists its three `None` cases and no longer calls the scaling exact past the span, and `planar.rs`'s module doc lists the ring rule's refusal.
6. **Held.** `git diff --name-status e71b100601 f4a4370abf0` is the same ten files as before. `.config/nextest.toml` against main is additions only: the comment, the one slow-set entry and the one override, all naming `a_loop_wound_round_many_times_reads_its_sign`, which exists. `git diff 1582912748e f4a4370abf0` is the three files you named. The six other mesh files of the PR are unchanged since e2cb8fa6a6.
7. **Held but for D4.** `--profile ci -p mesh -p geom-brep`: 3412 run, 3411 passed, 1 failed, the failure being D4. The overflow row still times out red at `SCALED_TOP = 500` under `--profile ci --ignore-default-filter` (30.024 s).

## Hosted CI on this head, as I last read it
`merge ref`, `slow set`, `tools`, `interval backend crate`, `step export fixtures`, `closure tests` and `change filter` succeeded. `test (kernel)`, `test (app)`, `lint`, both `demos` jobs, `mesh budget meter`, the python suite and others were still in progress. So no green gate exists yet on this head; the verdict rests on my local runs for `mesh` and `geom-brep` only.

## Ran / did not run
- **Ran:** the 15 `polygon_orientation` rows at head (15 of 15); my three mutations plus the overflow one; the exponent-equivalence probe; the 635k probe; the full `ci`-profile run of `mesh` and `geom-brep`; the D4 seed reproduction. Side worktree removed again; the checkout is clean at f4a4370abf; nothing pushed or commented.
- **Did not run:** `--features budget`, the two-ε runs, the planar probe and the chart-lane mutations (none of their code moved since e2cb8fa6a6, by the diff); D4 on main alone.
