# PR 8331 — the fix list (the finished review, adjudicated)

From the TESSLANE orchestrator, 2026-12-05. The review of `c02b6b71e7a` is in: NOT-MERGEABLE-AS-IS on three MAJORs, which you already have (`PR-8331-major-1.md`, `-major-1-ruling.md`, `-major-3.md`, `-major-3-ruling.md`, `-hosted-red-eps-rows.md`). This file is everything else, and the order of the one push. The reviewer's report is appended whole; where it and this list differ, this list rules, and say so in your report if you think the list is wrong.

A second review follows your push, on its head, of the whole unit. Write the PR body for a reader who has seen none of this.

## A. Already ruled (for the record; nothing new)

1. MAJOR 1: best-first, the clamp, `MAX_COUNT` on the total, rows — built at your local 38802e3fd7, accepted.
2. MAJOR 2: the ε rows (`PR-8331-hosted-red-eps-rows.md`). The reviewer adds one: the slow-set `near_a_cones_apex_…` row is red at ε 1e-6 locally (`GermSectionUnbuilt … TubeStraddles`), which no hosted step ran. Your `--no-fail-fast` legs at both ε are the list.
3. MAJOR 3: the prototype of A (`PR-8331-major-3-ruling.md`); what is built follows its report and my ruling on it.
4. MINOR a (the one-chord excess): built.

## B. New from the final report: taken

5. **A NaN or sign-set step sizes nothing, silently** (MINOR b; `Side::over`). The base sized each side through `ceil_count(s·Δt, h)?`, which refuses `StepNotPositive`; the head takes `(su·ℓ/hu).max(sv·ℓ/hv)` and `f64::max` drops a NaN. The refusal comes back where a side's step is read, with a row (a side whose step is NaN, and one whose step is −0.0 or negative, refuse typed and do not mesh).
6. **The premise rows are blind to a bound read over the wrong piece** (MINOR c): with a piece's bound read over the mirrored piece, `arms_on` and `trimmed::…step_within_its_lattice` stay green and only a count row and one digest move. Add the premise taken by a dense sample of the image per chord (the reviewer's probe shape: sample the stored image, compare the chord's chart extent with the step) on a pose that is not symmetric about its approach, so the mirrored mutant goes red on the premise itself. Then re-run that mutant and the reviewer's other eleven, and yours, on the fix-pass head, and give the table.
7. **One budget shared across an edge's sub-arcs in order** (MINOR d): the first sub-arc can spend it all. Under best-first the natural form is one frontier over all the sub-arcs' pieces; say what you built and hold it with a row (two sub-arcs, the second the near-pole one, the cap small: the second is still cut).
8. **`PIECE_SLACK` is inert on every pinned pose** (style; mutant "slack 1.0" moves no row and no digest). Measure asks and chords at slack 1.0 against 9/8 over the corpus and the near-pole families. If nothing moves, the constant goes and the prune is the floor's own ceiling; if something moves, a row holds the pose where it does and the doc says what it buys in one sentence.
9. **"The least dyadic partition" is said flat in four places** (`crates/mesh/README.md` `[mesh.sizing]`, `chords.rs` module doc, `schedule.rs` module doc, `Schedule`'s doc) and is not true of what is built (the prune's slack if it stays; the cap). One true sentence, said once in the code and once in the README: what the schedule is (a dyadic partition, each piece at its own count, never more chords than the whole span's own count, and what bounds its distance from the least one). The README sentence states what the code does and decides nothing new; say in the PR body what you changed there and that `git log -S` on the old sentence shows this unit wrote it.
10. **Text that describes the retired rounding**: `spline_image`'s doc, the `chords.rs` module doc ("or point `q·k` of a uniform count rounded up to a multiple"), `Ask`'s `joints` doc ("its count must be a multiple of"). True them or cut them.
11. **`settled` is the deleted production `settle` kept alive in the tests**, and `assert_eq!(settled(9, …), 12)` tests the helper itself. Delete both, and any row that only exercises them.
12. **`the_chord_count_is_the_ceiling_of_the_speed_times_the_span_over_the_step`** still says the arm's answer "feeds `n ≥ ⌈s·Δt/h⌉` and nothing else rows that step" and tests `ceil_count`, which the side asks no longer call. True it to what calls `ceil_count` now, or delete it if item 5 leaves it nothing of its own.
13. **`ceil_count(total, 1.0)?` used as a range check with a dummy step**: spell the check as what it is, where `sizing::MAX_COUNT` is read on the edge's total.
14. **`(a, b) != (t0, t1)` on floats chooses between a cached bound and a read one**, and your one-chord cure adds a second whole-span special case. Make both structural: the whole span is the root ask, known by where it is made, not by comparing ends.
15. **Count-only rows that get easier if the schedule turns unsoundly coarse** (`chords.rs`, the upper-bound row and `near < 2·far`): each takes the dense premise of item 6 beside its count, or says in one line why a coarse schedule cannot pass it.
16. **The search's arithmetic cannot wrap.** The reviewer's budget-off-by-one mutant hung a row for 17 minutes because a `usize` wrapped in release. Under best-first, no subtraction on the budget or the frontier can underflow (checked or saturating, with the branch that follows from it), and the depth statement in the module doc does not stand in for a work bound.
17. **`a_circle_beside_a_pole_builds_though_the_mesher_refuses_it`** (`sweep`, `spheres_crossing_off_every_edge`): the name outlived most of its refusals. Rename it for what it holds on the fix-pass head.
18. **The reviewer's three rows go in the suite** as ordinary tests, if yours do not already hold them: `Schedule::of((0.0, TAU), 13, 1, &[]).count() == 13`; the tilted pair at d 1e-5, δ 1e-4 with the budget not spent; the beside-a-pole 1e-3 unions meshing at δ 1e-1 (with whatever MAJOR 3's cure leaves of the δ sweep).
19. **Crease joints on a lattice-reading rim of several sub-arcs** (claim 4) are held by inspection only: neither you nor the reviewer has such a face. Try to mint one by hand (a face that reads a lattice whose rim is stored as several sub-arcs); if it cannot be built in under an hour, say in the PR body that the bitwise joint claim is held on flat sides and by reading, and why no body reaches it.
20. **Filed, if not already rows on the owning slates** (grep first; `work.py territory --files -`): the tilted pair at radius 1e3 does not build; cone ∖ ball does not build at d ≤ 1e-3 on either tree; the two ε-row refusals of `PR-8331-hosted-red-eps-rows.md` item 3.

## C. The orchestrator's own items

21. **Merge `origin/main`** (PR 7615 is in at 9fc42bd4739) and, when it is pushed, PR 8033's new head (`origin/tesslane/projected-spline-trims`; I will tell you). PR 8033's fix pass re-writes `speed.rs` `HALVING_DEPTH`'s doc; after the merge, read it: the reviewer's point is that the *premise* is gone with this unit (nothing refuses an edge by count before that depth limits the bound), not only the names. If the merged doc still argues from a refusal that no longer exists, true it here.
22. **The renders**: `demos/renders/sheave.png` moved (16,688 pixels in a band, x 362 to 838, y 278 to 403, greatest channel difference 40) and both montages. Say in the PR body which sheave face's chords moved and why the new frame is right. Your push will need `[render]` in a commit subject again if MAJOR 3's cure moves frames.
23. **`sweep`'s meshing modules are re-taken on the fix-pass head** (the PR's "683 of 688"; the reviewer did not re-take them), with the failing rows compared against the merged base, not the pre-merge one.
24. **The PR body**, every sentence the review found false: the three of MAJOR 1; "`mesh` all pass" (say at which ε, and give the ε legs); "no edge is finer"; "What still refuses" as the whole list over the δ range; the mutant table re-counted; "not run" as the whole of what was not run. Send the body text with your report (the PR is mine to edit).
25. **Pre-push**: the unit's rows at ε 1e-6 and 1e-12 `--no-fail-fast`; clippy `--all-features`; `scripts/run-gates.sh` or the gates the diff touches; both demo roots if a public signature moved; new rows timed alone against 0.25 s, the slow ones named in `.config/nextest.toml` in the exact-name shape; `python3 scripts/work.py lint`.

## D. Not taken

- The title of `work/tesslane/a-projected-spline-images-speed-bound-on-a-sphere-is-eleven-orders-loose.md` ("…at the chord budget"): that row closes with PR 8033; leave it.

## Order

MAJOR 3's prototype report first (it may change what is built). Then B and C on top of 38802e3fd7 and the ruled cure, the merges, the pre-push list, ONE push, and the report: per item what was done, the mutant table, the ε legs, `sweep`'s modules, hosted CI polled to its end in the foreground, and the PR body.

---

## The reviewer's final report

REVIEWER lane — FINAL REPORT, PR 8331 @ c02b6b71e7 (base 06c254b763). Three MAJORs were sent as demonstrated (messages 1–3); this closes them out.

**Verdict: NOT-MERGEABLE-AS-IS.** The schedule is sound wherever I measured it (no chord past a step in ~700 cells); what blocks is the work bound and its claims, a base→head fold regression, and the unit's own rows red on the gate.

## Findings
- **MAJOR 1 (DEMONSTRATED)** `schedule.rs` `best` / `MAX_PIECE_ASKS`, `chords.rs` `Side::over`: the search exhausts on the tilted pair at fine δ, depth-first-left, leaving the rest at a near-uniform count. d 1e-5/δ 1e-4: 25,449 chords (3,828 with the cap lifted); d 1e-6/δ 1e-4: `ResolutionOverflow { 56658389 }` (4,557 lifted; δ 1e-3 meshes); d 1e-4/δ 1e-5: 3,613,768 chords on one edge, meshed in **794 s** (same balls at d 1e-1: 4.2 s; base: instant `ChordBudget`). The 9/8 prune never fires near the approach (leaf count/floor 20–800), so asks ≈ 1.2 × chords and pass 4,096 at ~3,400 chords. Falsifies "no pose reaches", "most asked 1,615" (3,751 at d 1e-4/δ 1e-4), "never a refusal".
- **MAJOR 2 (DEMONSTRATED)** hosted run 47541256389 on this SHA, `test (app)`, the ε step: `chords::tests::near_a_pole_the_count_grows_as_the_log_of_the_distance` red at ε 1e-6 and 1e-12, `the_schedule_is_the_same_whichever_side_asks_first` red at 1e-12 (the fixture's union does not build there). Reproduced locally; locally the slow-set `near_a_cones_apex_…` is also red at ε 1e-6 (`GermSectionUnbuilt … TubeStraddles`), which no hosted step ran. `test (kernel)`'s red (`a_flush_union_at_the_session_boxs_wall_holds`, ε 1e-12) is the base's: same FAIL line in run 47525812360 on 06c254b763.
- **MAJOR 3 (DEMONSTRATED)** circle beside a pole at 1e-3, a∪b, b∪a, a∖b, δ 1e-1: base Ok (1,779 verts) → head `FoldedTriangle`; head meshes at δ 2e-1 and 7e-2 either side. Same three cells regress at ε 1e-12. Mechanism not established.
- **MINOR a (DEMONSTRATED)** `chords.rs` `Schedule::of`, `share = (b − a)·own/span` then `.ceil()`: on the whole span this is not `n` in f64. `Schedule::of((0, 2π), n, 1, &[])` returns n + 1 for 150 of n ≤ 2000 (13, 26, 52, 83, 99, …); 3,143 of 80,000 (span, n) pairs. In bodies: 10 of 1,846 edges one chord finer than the base (rod gap 1e-4: 23 vs 22; donut × rod: 15 vs 14, 11 vs 10). Claim 2 and `Schedule`'s doc ("never finer than the whole span chorded at…") are false by one chord, and these are point moves on edges no cut touched that "What moves" does not list.
- **MINOR b (BY-INSPECTION)** `Side::over`: the base sized each side with `ceil_count(s·Δt, h)?`, which refuses a NaN or sign-set step (`StepNotPositive`). The head computes `(su·ℓ/hu).max(sv·ℓ/hv)`; `f64::max` drops a NaN, so a NaN step now sizes nothing, silently. Only the total meets `ceil_count(total, 1.0)`.
- **MINOR c (DEMONSTRATED by M9/M12 below)** the rows that check the premise (`arms_on`, `trimmed::…step_within_its_lattice`) stay green when a piece's bound is read over the mirrored piece; only a count row and one digest see it. No row runs the tilted pair below δ 1e-2, and none asserts a real pose stays under the cap.
- **MINOR d (BY-INSPECTION)** `Schedule::of`: one `budget` is shared across the sub-arcs in order, so the first sub-arc can spend it all (the same depth-first unfairness as MAJOR 1, across joints).
- **MINOR e** stale text, listed under Style (speed.rs, `spline_image`, module doc, `Ask::joints`, README "least").
- **NOTE** without the cap the search has no practical bound: mutant M4 (budget off by one; `usize` wraps, overflow checks are off in release) hung `a_cut_is_kept_one_chord_under…` for 17 min until killed. "Depth at most the span's binary resolution" is not a work bound.
- **NOTE (base's)** the tilted pair at radius 1e3 does not build (boolean); cone ∖ ball does not build at d ≤ 1e-3 on either tree.

## Claims
1. **Held.** My probe: 24-point dense sample of the stored image per chord, endpoint step and arc extent, image checked against `surface.eval` vs the carrier (≤ 7e-11). 460 cells at ε 1e-9, 78 at 1e-6, 153 at 1e-12; tilted d 1e-1…1e-6, 16 spins, beside a pole 1e-1…1e-9, rod by/round the pole, cone × ball, cone × rod, donut × rod/ball, loft, elbow, lantern, lentil, waisted, dome, spool, turned ball × cylinder; δ 1e-1…1e-4. Worst 1.000000, none past 1 + 1e-9.
2. **Falsified by one chord** (MINOR a). Otherwise held: my rebuilt uniform count equals the base's actual count on all 1,846 edges. No edge with joints found to test that half.
3. **Held.** Row + inspection (a max-fold over the sides); both halves' images are evaluated at the edge's own parameter (`trimmed.rs`, `image.eval(t)` at `chords.params`), so a piece is one piece on both faces. Mutant "first side only" reds three rows. Covered both-near-pole (tilted pair), lattice vs none (rod's cylinder arm).
4. **Held by inspection only.** `at(k)` is the expression, and `interior()` pushes a cut's `a` unchanged. No body of mine has a lattice-reading rim of several sub-arcs either (max joints 1 in every cell; the loft cuts its walls at the joint). M5 is caught, by the flat-side row.
5. **Corrected.** The floor is a lower bound by its argument and nothing I ran contradicts it. "Least" is not true of what is built: the 9/8 slack by construction, and exhaustion by 6× (MAJOR 1). Unexhausted, cap 2¹² and 2²⁰ give identical totals.
6. **Falsified** (MAJOR 1).
7. **Falsified for folds**: beside 1e-5 folds at δ 7e-2 and 1e-3 between δ that mesh; beside 1e-3 at 1e-1. For refusals I found none out of order (`ResolutionOverflow` only toward finer δ), but exhaustion order gives no guarantee.
8. **Falsified** (MAJOR 3). `mesh` whole, release, slow set in, ε 1e-9: head 599/599, base 590/590. Differential on 452 cells: Ok→Ok 302, refusal→Ok 114, refusal→Fold 15, Fold→Ok 6, Fold→Fold 2, Ok→Fold 3, no panic. The 1e-7 cells reproduce as pinned (3 folds, 3 draws at δ 5e-3); what the fold is there I did not establish. `sweep`'s meshing modules: NOT re-taken locally.
9. **Held** on the cells read: my 21-point distance sample, winding and divergence volume on tilted d 1e-3 (δ 1e-1…1e-3: worst 0.39–0.49 δ, volume 7.8628 → analytic 7.8686), beside 1e-5 ×6, r 1e-3 ×3, rod gap 1e-6 at δ 2e-2 and 2e-4 (worst 0.56 δ), cone d 1e-2…1e-5. Counts match the table (292 chords; 1,094; 104; 28–39).
10. **Held.** Counts identical, bit for bit in the totals, moved, turned, moved and turned, and at radius 1e-3 with δ scaled. Spins at d 1e-5: 483–516 off the vertex, 292 on it. The halving is the rule, not a defect: the premise holds in all 32 spun cells, so it shows what dyadic cuts cost when they do not land on the approach (~1.7×).
11. **Corrected.** One live reader left: `geom-brep/src/pcurve_cache/speed.rs` `HALVING_DEPTH`'s doc. No Python, stub, viewer or demo reader. `ThroughPole` still answers (d 1e-8), `MAX_COUNT` still bounds. Hosted demos, viewer and python jobs green.
12. **Held.** By inspection the reader is `speed_bound` with the spans hoisted; the dense premise and mutants M6/M9 show the bound read is the piece's own.
13. The per-chord sentence is **true of the code as measured**, and the theorem's premise is the same sentence it was. "The edge's least dyadic partition" is not true (5). The re-wording changes how the code meets the clause, not what it decides.
14. Mutants, `mesh` lib rows + `route_rows`: tie cuts → `S::a_cut…`, 2 digests. Never cut → 9 rows. Whole bound → 3 chord rows, 2 digests. Budget off by one → hang + `S::an_exhausted…`. Joint one ulp → `the_joints_are_settled…`. Mine: bound over half the piece → `each_arm…`, spin row, `trimmed::the_sphere_arms…`, 2 digests. Mirrored piece → spin row + 1 digest only. Carrier share dropped → `the_joints…`, 2 route rows. Slack 4.0 → 2 phase rows, 2 digests. Cap 2⁶ → 4 rows. First side only → 3 rows. **Slack 1.0 → nothing red, no digest moves**: the 9/8 is inert on every pinned pose.
15. **Corrected**: unlisted are the n + 1 edges and the folds of 7/8. In `mesh` no other pin moved (suite green with only `route_rows` re-pinned).
16. **Held.** Hosted default-ε step (0.25 s bar), slow-set step and slow-set-names step green in both test jobs. Rod far from the pole: head median ≈ 0.14 s vs base ≈ 0.09 s under load, most of it the chord pass (0.07–0.2 s).
17. **Reproduced** at d 1e-6 (the row's message, cell for cell) and at 3e-6; 1e-7 refuses typed instead. The base's by the diff (no `ssi`/`topo` file in the unit); not run on the base.
18. `work.py lint` ok. PR body sentences that are false: the three in MAJOR 1, "`mesh` all pass" (ε 1e-9 only), "no edge is finer", "What still refuses" as the whole list.

## Spec deviations
Reported by the PR: the 1e-7 folds; the cone row filed; rods far from the pole slower. **SILENT**: exhaustion reachable on its own pose; n + 1; folds at other δ incl. a regression; own rows red off ε 1e-9; the `StepNotPositive` guard gone from side steps.

## Style
- `geom-brep/src/pcurve_cache/speed.rs:536-543` — `HALVING_DEPTH`'s doc argues "the mesh refuses its edge by count before this depth is what limits the bound", naming `MAX_SPHERE_EDGE_CHORDS` and `ChordBudget`. The names are gone and so is the premise: nothing refuses first now. A drifted invariant, not only a rotted sentence. *sure* (names), *likely* (premise).
- `mesh/src/schedule.rs:56-65` — `MAX_PIECE_ASKS`'s doc says an edge that reaches it "has an image whose bound stays loose against its chart displacement over two thousand cuts", as if rare. The ordinary near-pole circle is that image. A causal story nothing measured. *sure*.
- `schedule.rs:50-54` `PIECE_SLACK` — a knob no pinned pose exercises (slack 1.0 moves no row and no digest). Justified at length beside code it does not affect. *sure*.
- `mesh/README.md` `[mesh.sizing]`, `chords.rs:33-34`, `schedule.rs:1-11`, `Schedule`'s doc — "the least dyadic partition" stated flat in four places; `schedule.rs`'s own last paragraph says "only finer than the least one". Two spellings of one fact. *sure*.
- `chords.rs:833-839` (`spline_image`), `:58-64` (module doc, "or point `q·k` of a uniform count rounded up to a multiple"), `:606-608` (`Ask`, "its count must be a multiple of") — describe the retired rounding; no count is a multiple of anything now. *sure*.
- `chords.rs:1124-1132,1162` — `settled` is the deleted production `settle` kept alive in tests, and `assert_eq!(settled(9, …), 12)` tests the helper itself. A second version that never left. *sure*.
- `chords.rs:1750-1765` `the_chord_count_is_the_ceiling_…` — still says the arm's answer "feeds `n ≥ ⌈s·Δt/h⌉` and nothing else rows that step", and tests `ceil_count`, which the side asks no longer call. *sure*.
- `chords.rs:577` — `ceil_count(total, 1.0)?` used as a range check with a dummy step; counts travel as `f64` and are cast at the end. Not how I would carry a count. *likely*.
- `chords.rs:484-487` — `(a, b) != (t0, t1)` on floats chooses between a cached bound and a read one. A mode switch by bit equality of span ends. *unsure*.
- `schedule.rs:86-110` — depth-first with one shared budget makes the result depend on which half is searched first; a best-first order would not. Taste, and it is MAJOR 1's shape. *likely*.
- `chords.rs:1531-1562`, `:1626-1664` — count-only rows (an upper bound, `near < 2·far`): both get easier if the schedule turns unsoundly coarse. *likely*.
- `chords.rs:1439-1471` `spun_pair` — a fixture that `.expect`s a boolean with no ε stand-down, beside a sweep row that pins the same body red at 1e-12. Class: any new `mesh` row building a near-pole boolean; I would look at every caller of `tilted_pair`/`spun_pair`. *sure*.
- `work/tesslane/a-projected-spline-images-speed-bound-…-eleven-orders-loose.md` (status `review`) — title and body still end at "the chord budget". *unsure* it matters.
- `sweep/tests/spheres_crossing_off_every_edge.rs` `a_circle_beside_a_pole_builds_though_the_mesher_refuses_it` — the name outlived most of its refusals. *unsure*.
Questions exercised: Q1 (prose and constants greps over the touched files), Q2, Q3 (mutants), Q4 (retired-name and retired-premise sweep, repo-wide), Q5, Q6, Q7, Q8 (`schedule.rs` whole; `chords.rs` non-test whole plus the new rows).

## Rubric
- Idiom/structure 3 — the search is small and clear; the work bound's failure mode and the f64 count plumbing let it down.
- Test quality 2 — 11 of 12 mutants caught, but the premise rows are blind to a mirrored bound, nothing reaches the cap on a real pose, three rows red off ε 1e-9.
- Doc/comment honesty 2 — "least", "never a refusal", "no pose reaches", "no edge finer" are each false as written; several docs describe the retired rounding.

## Executed / read only
Executed (release; both trees built outside the checkout, now deleted): my probe on head and base; the search rebuilt at two caps; `mesh` whole on both; 12 mutants; pose/scale; ε 1e-6 and 1e-12 (head probe and rows; base probe at 1e-12); the cone row; `work.py lint`; hosted checks read job by job and step by step on head and base. Read only: `sweep` test diffs, tracker rows, renders (none looked at), the K-stream pins' values. Not run: `sweep`'s suites locally, clippy, `run-gates.sh`, the slow-set name script (it wants a nextest listing on stdin; its hosted step is green). Nothing committed, pushed or posted.

Rows worth keeping: `Schedule::of((0.0, TAU), 13, 1, &[]).count() == 13`; the tilted pair at d 1e-5, δ 1e-4 with the search's budget not spent; beside-a-pole 1e-3 unions meshing at δ 1e-1.
