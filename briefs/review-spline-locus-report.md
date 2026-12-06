# Review: PR 8395 `embed/spline-locus` at `2336e270d03da0a021ec2626d56e1f8e98d68c12` (unit diff `fb804ea317...2336e270d0`)

**Verdict: APPROVE-WITH-FIXES.** The reading is sound everywhere I could push it (no reading past the sampled distance to the whole carrier in 4800 clamped and 880 periodic readings, `f64` and `Interval`), the author's three mutants reproduce, and the tour row passes and goes red both ways. One MAJOR, a test gap: the periodic arm's only row cannot see a degraded bound, and at `Interval` it is already reading the fallback.

Probe branch: `embed/spline-locus-review-c3b779` (`d804eeed4`, `7bbb01bfd0`): `crates/geom-brep/src/extent/review_probe.rs` (probes A to D), env-switched mutants in `extent.rs` (`REVIEW_MUTANT=n`, one build, read once), and prints in the tour row.

## MAJOR

**M1. The periodic arm's only row cannot go red on a degraded bound, and at `Interval` it does not exercise the arm's pieces at all.** DEMONSTRATED. Class: test gap (the row's own subject, and the program's "red when the bound degrades" rule).
- Mutant 10 (a `Periodic` locus read as ONE cover, the whole loop's net, in `Locus::of` and in the reference): **survives all 41 `extent::` rows, slow set included.** The hoop is planar and the band stands square off its plane, so the whole net's hull already reads exactly `w` from every top station. Same shape on the clamped half (the wave is planar, the strip stands in `z`): mutant 9 (every spline locus as its whole net, both readers) leaves both new unit rows green. It is killed only by the pre-existing `a_face_beside_a_spline_runs_under_its_true_run` (clamped) and by the tour row.
- At `Interval` on the row's own hoop (probe D): the locus span is `(0.37, 0.37 + 1)`, the sum rounds, so its end is a box, every halving inherits it, **64 of 64 pieces have a non-point end**, `cover_over`'s periodic arm finds no view and returns the whole loop's net. A station 0.1 inside the hoop in its plane reads `f64` 0.099743 and `Interval` [0, 0]. The row's `Interval` side passes on that fallback.
- What the row does catch: too long (mutant 6, half a period: red, 1.343) and collapsed to zero (mutant 11, no cover: red, 0).

## MINOR

**m1. "One period from 0" is not equivalent to the head at `Interval`; it reads better.** DEMONSTRATED. Class: code and claim. Mutant 3 on probe D's station: `Interval` [0.099698, 0.099698] against the head's [0, 0] (its ends are held points). At `f64` the two differ by up to 5.8% of the true distance on my loop (piece placement), both under it. So the PR body's "survives, by construction ... nothing depends on it" holds for the rows, not for the reading. Probe C, run-back loops and starts outside the base turn at `Interval`: most read the fallback (least `lo`/truth 0.0000) where `f64` reads 0.78 to 0.82.

**m2. The clamped arm at `Interval` falls to the whole net on any domain whose middles round.** DEMONSTRATED (probe B). Class: code, the base's (`span_cuts` halves with `mid_param` in `T`; `spline_pieces` refuses a non-point end). The same wave on `(0.1, 0.7)` or `(1/3, 5/7)`: 64 of 64 pieces off a point, an in-plane station 0.12 off reads `f64` 0.119768, `Interval` [0, 0]; on `(0, 1)` and `(-3.7, 3.55)` it reads 0.119768 at both. In probe A, 247 of 400 random domains have such a piece. The old reading over a span had the same hole, so not a regression; the unit's `Interval` pin sits on a dyadic domain and does not see it. No row found in `work/` for it.

**m3. "New never exceeds old" is false pointwise.** DEMONSTRATED, harmless. Class: claim. Probe A: 2 of 3840 forward-span readings have new > old (trial 296, degree 5, span `(1000.12, 1000.46)` of `(1000, 1000.6)`: a beside station new 1.642e-2, old 1.140e-2, sampled truth 2.552e-2; a far one +8e-6 relative). Different piece partitions; both stay under the truth. A third hit is on a reversed span, which the old reading had no meaning for.

**m4. The doc comment states the measured case as a law.** BY-INSPECTION. Class: doc. `extent.rs:2156-2159`: "it is where the two faces' surfaces meet". True of the loft seams measured. A spline with interior knots can lie on both surfaces over the edge's span and leave one past a knot; nothing checks it. The error it makes is the conservative one (a shorter lever).

**m5. The filed near-run row cites symbols that are not on the branch.** Class: doc. `Chords::of(shared)` and `from: vec![piece(span)]` do not grep on `origin/embed/near-run` at `d720a3f45a`; the spelling there is `RunFrom::Span` (`near_run.rs`: "Distances are from `edge`'s own span"). The substance stands.

## The claims

1. **Lower bound: held. New ≤ old: falsified pointwise (m3).** 400 splines (degree 1 to 5, five domains including `(12.3, …)`, `(1000, …)`, `(0.1, …)`, interior knots at multiplicity 1 to p, half rational), spans at the start, middle, end, whole and reversed, stations on, beside and far: 0 readings past the 4001-sample distance at either scalar; on-curve stations read exactly 0. Tightness new/truth: p10 0.864, p50 0.992 at `f64`; at `Interval` p10 0.000 (m2).
2. **Domain "as held": held.** Every knot vector is clamped by construction (`KnotVector::new` refuses `StartNotClamped`/`EndNotClamped`), a built carrier's knots are points, the span is no longer read so a span past the domain by a rounding cannot matter. Box ends: see m2 (the middles, not the domain's ends, are what become boxes).
3. **Periodic arm: sound at `f64`; `Interval` see M1, m1.** The period is the stored `period` (the base opening's length by construction, so "a period that is not the domain's length" cannot be built). `eval` reduces by whole periods into the two-turn opening; `clamped_view` shifts any span whole turns back and restates. Probe C, 11 starts from −2.75·T to 5.25·T, as built and run back: 0 pieces without a cover, 0 without a view, 0 readings past truth. The unit's row reaches the second turn of the two-turn opening (24 of 64 pieces) but no restated view and no run-back loop.
4. **Both readers: held as stated, and yes, still one reader checking another.** Mutant 8 (`locus_span` returns the span for splines, both readers): the two equality rows stay green; red only by the strip row (3.7252, clamped) and by the tour row (kept 0.030406 against sampled 0.027197). For `Periodic` the strip row is the only guard.
5. **Pins: both unit rows re-run green; the tour row re-run green** (734.7 s with two other copies running; 32 runs, 8 over-read, kept/sampled 0.9911 to 0.9960). Tour row red both ways: mutant 8 (too long, above) and mutant 9 (degraded: kept 0.027333 against sampled 0.033083, 0.826). Unit rows: red on too long and on zero; **not** on degraded-to-whole-net (M1). The control row asserts 0.05 to the bit and is green under mutant 9.
6. **Mutants.** Author's: (1) span in `Locus::of` only: red by the strip row, `a_pieced_locus_reads_each_stations_distance_as_its_covers_do` (slow set) and the fuzz row. (2) span in the reference only: red by those two equality rows. (3) one period from 0: survives. All as reported. Mine: (4) clamped arm reads the hull of span and domain: survives, equivalent while spans lie in the domain. (5) domain from the first and last knot: survives, equivalent (clamped). (6) half a period: red, strip row. (8), (9), (10), (11): above.
7. **Partly could not tell.** Tour spout union: builds and passes tier 3 on the head; every short-span kept run within 0.4 to 0.9% under its sampled run. Not run: the sweep readings (no sweep build), the whole walk. Fatness against the threshold: not measured; runs are 1.8e-2 to 3.0e-2, so a 0.5% drop crosses a 1e-8 band only at sin θ near 5e-7.
8. **Held** for `RimPieces::pieces` (`wedge_reach.rs:711-721`, the face's own odd-use edges over their own spans), `arcs.rs:212`, `containment.rs:1448`, `sphere_region.rs:398` (covers of arcs as arcs, no shared locus). The PR's patterns do not match `cover_over(`, `edge_cover` or `arc_cover`; I read those hits in `rim_wedge.rs`, `zip.rs`, `wedge_reach.rs:601` and found no locus reader.
9. **Held.** All three doors and `KeptRun`'s re-export are `#[cfg(any(test, feature = "test-support"))]`; the feature reaches the tour through `[dev-dependencies]` only. `spout_union_body` is an ungated `pub fn` the walk does not call; walk output unchanged by inspection, not executed.
10. **Confirmed.** `live::tests::production_reads_an_edges_curve_only_through_the_view`: red on the head with one violation, `topo/src/census.rs:6811` (`curved_edge_at`). `live.rs` and `census.rs` are byte-identical at `origin/main` (`f03693290`), `fb804ea317` and the head; the same test binary run over the base's sources and over `origin/main`'s sources is red with the same line. **Red on `origin/main`.** Endpoint census and the seven 1e-12 rows: not run; the diff touches neither `clearance.rs` nor `injective.rs`.
11. **Argument.** Sentence 1 cites `[topology.tiers]` for "the supremum over the face"; the clause defines the run to where the face FIRST ends ("the nearest such part or ... its own far side, whichever is nearer"); the supremum is `BoundaryStations`' doc alone. Sentences 2 and 3 are true as written for the measured seams and speak of the surface, correctly; the step to "is not lever" is a choice of the conservative reading, since past the cut the other FACE is not there. Sentence 4 ("would need the whole carrier anyway"): unsure; a foot at an arc's end can be read from the arc. The filed row states the question fairly and claims no measurement beyond the reading it describes (m5 aside).

## Style

Exercised: Q1 (prose and data greps over `extent.rs`, `rest_facts.rs`, the tour test), Q2, Q3 (by mutants), Q4, Q5, Q6, Q7. Q8 not done: I did not read `extent.rs` end to end (read 1900 to 2310, the rows at 3440 to 3660 and 3840 to 4000, `locus_fuzz.rs` whole).

- `extent.rs:2247-2259`, `2261-2278`, `2078-2083`, `2065`. "The locus of a shared edge of kind K" is not stated once. `Locus::of` takes a line and a circle whole by early return; `locus_span` then restates `Circle => (0, τ)` and `Line => span`, arms `Locus::of` never reaches, and restates `is_centred_oval`'s roster where it used to call it; `oval_clearance` spells the whole turn a third time. Its doc says "the carrier's whole" and then excepts the line. **sure**
- `extent.rs:1990-1995`. The reference cuts 64 covers of a line or circle over `locus_span` and then discards them in the `About` arm. The two never-reached arms above exist to serve this. **sure**
- `extent.rs:1990-2012`. The reference builds `Locus::of` itself and shares `locus_span`, the gauge and the `About` arm with its subject; for a spline what it checks independently is `Pieced::nearest_from` against `Cover::distance_range`. The base unit's finding again. **sure**
- `extent.rs:3469-3470`. `(spline, (0.0, 1.0))` and `(spline, (0.25, 0.8))` are now one locus twice. **sure**
- `extent/locus_fuzz.rs:1-8`, `104-105`. The header promises random spans; the spline arm's span draw (a point span on a fifth of trials) is read by neither reader now. No periodic carrier is drawn. **sure**
- `extent.rs:3631-3650`. `..._reads_its_run_unchanged` names a history; the row asserts a closed form that the whole net alone satisfies (green under mutant 9). **sure**
- `extent.rs:3581-3629`. Both strips stand square off a planar curve, the one pose where a hull reads the truth. **sure** (M1)
- `extent.rs:2156-2159`. A justification inside a variant's doc, asserting a geometric fact of every carrier (m4). **likely**
- `extent.rs:2255`. `span.0 + period` in `T` decides, silently, whether an `Interval` reading has pieces. The clamped arm reads ends "as held"; this arm computes one. **sure**
- `extent.rs:2111-2123` against `geom/src/cover/readings.rs` `spline_pieces` ("each interior one computed from the window's ends and entered as the constant it is"). Two cutters of one window, one keeping its cuts points and one not; the base's. Class: other halving loops in `T` feeding `ParamWindow`. **likely**
- `rest_facts.rs:400-417`, `426-452`, `461-489`. The same walk (edges, certified curve, `edge_faces`, `facts.edge_run`) written three times; the new door is the third. **sure**
- `demos/tour/tests/teapot.rs:73-89` against `extent.rs:3842`. A second `sampled_run`. **likely**
- `demos/tour/tests/teapot.rs:108`. The population is chosen by `run.span == domain` on `f64` pairs; a span one ulp short would join it with nothing to read. **unsure**
- `demos/tour/tests/teapot.rs:59-67`. The module doc carries a measurement ("up to an eighth farther"); only "more than a twentieth, 8 runs" is pinned. **likely**
- The 712 s. Phases on the head: `spout_union_body` 712.3 s, `geometric` 22.3 s, the door 0.2 ms, the sampling loop 67 ms (20 stations a face). The cost is the scene's; the nightly beside the other spout-union rows is the right home. **sure**
- Row "Residue, not this unit's" (a face past a clamped domain's end reads its distance to the curve's end): disclosed in the unit's own row, in no issue file. **sure** (Q6)

## Spec deviations

Reported by the author: barring stations past the arc not built; near run filed, not fixed; periodic mutant survives; hosted CI, the sweep at two eps and the walk not run on this head. Not reported: the `Interval` fallback on the periodic row (M1) and off dyadic domains (m2); new > old (m3); the residue has no issue.

## Rubric

- Idiom and structure: **4**. A four-line `match` replaces a predicate; cost is the restated roster and two dead arms.
- Test quality: **3**. Overshoot is pinned three ways and the tour row is two-sided; the periodic arm has no degrade side and no `Interval` exercise.
- Doc and comment honesty: **3**. PR body is careful about what was measured; the code comment and the row generalise it; "equivalent by construction" is true of rows, not readings.

## Executed, as against read

Executed: probes A to D; 11 mutants over all 41 `extent::` rows (slow set included); the `live::` row on the head and over the base's and main's sources; one tour build; the tour row on the head and under mutants 8 and 9. Mutants were one env-switched build, not separate builds; mutants 9 to 11 add a `Locus::Whole` variant.
Read only: the sweep's kept-runs row and its readings; endpoint census; the walk; clippy, fmt, doc gates; `near_run.rs` on its branch.
Wall clock: about 1 h 30 min by the sum of the timed runs (11 m 45 s and 10 m 19 s builds, 12 m tour runs); the box's clock ran slow and reads 02:54 to 03:42 UTC.
