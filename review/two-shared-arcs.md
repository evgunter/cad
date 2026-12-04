# Review B: two-shared-arcs (PR 8195, frozen head `6d359244`)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. One disclosure is false as worded (MINOR-1, DEMONSTRATED).
Probes and the mutant harness are on `embedcorner/review-two-shared-arcs-b`. `PMUT` takes a comma list;
the probe rows are `presentation_rows::probe_b_*`.

## Claims

1. **One curve: HOLDS.** `one_conic` asks for one *point* value: one centre, axis, radius (`one_value`, `injective.rs:13673`).
   - Probe `probe_b_arcs_of_two_conics_a_band_apart_are_not_one` builds a lower arc through both vertex keys on a circle
     offset by ε, 1e-12 or 1e-9, in radius, in-plane centre and out-of-plane centre, about either vertex. None is read.
   - The join at P without S′: see MINOR-1. On geometry consistent with the vertex keys, it cannot be built.
     I built it with the far end off the key (`probe_b_g1w_alone`): refused on the head, read under `g1w`.
2. **Each face's side: HOLDS.** `probe_b_swapped_and_reversed_keep_the_loops_side` covers disc and outside, either vertex
   (the mirror), the keys swapped (the lower arc read first) and the lower arc restated run back on the `+z` circle
   with its use turned to match. Every case gives the loop's side. Run back with its use *not* turned, it is refused.
   - "Two faces on the same side" is not an overlap where the carrier arm reads it (plane × cylinder: the plane face is
     off the cylinder on either side). Where both faces lie on one carrier, the arm needs one face strictly off it.
     I agree with the PR's reduction of this to the loop one-way row.
3. **The whole span: HOLDS.** `bothspan` reds `two_shared_arcs_of_one_circle…` (its `t` straddles the vertex) and my
   swap probe at unit level. At body level, `bothspan` reds the solid row at the "asked alone" assertion (`:382`).
4. **Two keys at one point: HOLDS, by inspection.** The `(true, true)` arm needs a common end *by key* in `at`.
   Two keys at one point share none, so `corner_of` returns `None` as before (`:7867`). I did not re-trace 5v3/6v3.
5. **Guards and mutants: HOLDS for the table, MINOR-1 for the disclosure.** Each mutant sits at its selection site
   (`both_arcs`, `through_of`, `present_curved`, `corner_of`).
   - **Singles:** every one reds the row the table names. On the body row, `noboth` and `bothpast` red at `:359`,
     `bothspan` at `:382`, and `g1w,oneway` stays green (soundness guards, as disclosed).
   - **All 21 pairs of the seven** red at least the union of their singles. `g1v,g1w` additionally reds the kink row
     and my band-apart probe, since `one_conic` is then asked nowhere. No masking seen.
6. **Composition: HOLDS.**
   - The lens arm is unchanged: `reading_in` takes `c.lens` before `c.both`, and `lens_or_on` keys on `lens` alone.
   - The composed exit is untouched.
   - The sibling `embedcorner/closed-curve-vertex-alone` (`9ac791d1`) adds no corner kind. Its readings are
     vertex-alone, where both walls are unshared. The only overlap is the `posed_rows` doc line both edit, a textual
     conflict.
7. **Nothing certifies that should not: HOLDS on what exists.** I re-tallied `census-{before,after}.txt` per test, keys
   and depths normalised: 3171 asks each side, 97 `Crosses` each side. Only the three witness tests' multisets
   differ, refusal → refusal, as tabled. The tour walk I took as reported; I did not re-run it.
8. **CI: HOLDS.** Run 47361165224, kernel: the only FAIL is `ruled_region_rows::a_cones_circle_legs…` (×3 ε), main's
   known red. Every other job is green or skipped.

## The orchestrator's checks

- **Disclosed covers.** Only `g1w` claims a cover. I built the input that reds it with `g1v` intact (MINOR-1).
  - `oneway` reds its own row alone: a "no body" disclosure, not a cover.
  - `g1v` reds the posed row alone.
- **No fallthrough: a loss nowhere, and not a soundness matter.** Where `both_arcs` *declines*, `present_corner` returns
  `None` and the fallbacks run, so the quarter-turn asks still go to `beside_curve`. Where it *reads* and
  `present_curved` errs, the error stands. Before, that cell fell to `vertex_corner`/`curves_corner`, which need
  unshared walls, then to `beside_curve`, which was `Structural` (`corner_read` was false) or `Local` with a vertex in
  the cell. So no earlier reading is lost, and the census shows no `Embedded` lost. Refusing certifies nothing.
- **The refusal kind.** The `Budget{Depth}` is honest: the re-pinned row asserts that its pair is the cap's plane ×
  the bore wall sharing no edge. That is the filed P1's pair, which no arm parts at any depth, so the budget is what
  stops it.
  - Nothing else pins the old typed refusal. The only other `Edge … Departure` literal outside the three rows is a
    synthetic value in `editor-core/tests/refusal_concision_chains.rs:6145`, and CI is green.
  - The cost (×1.6–2 on three rows) is recorded but has no bar (S9).
- **The quarter-turn arcs: fail-closed.** `one_stated_conic` (exact restatements) and the interval path (`one_line(u_ref)`,
  equal semi-axes) both say two. `both_arcs` then returns false and `reading_in` returns `None` before any `Curve`
  reading, so no other corner reading sees a `both` corner. `corner_read` then gives `Structural`, as before.
  The only other readers of `one_conic` are `continues` and `lies_back`, and neither is reached for a `both` corner.

## Findings

- **MINOR-1 (DEMONSTRATED): the `g1w` disclosure is false as worded.** `both_arcs`' doc (`injective.rs:8494`) and
  the PR body say "no row reds it alone" and that `g1v`, one conic and "under a turn" imply it.
  - `probe_b_g1w_alone` reds `g1w` alone: the lower arc is on the upper's own circle but spans a quarter turn, so
    its far end is not where key `w` sits. It is one conic, under a turn and G1 at `v`, yet not G1 at `w`.
  - The real cover is that each arc's parameter ends lie at its keyed vertices, which tier 3 owns, not `g1v`. The
    substantive claim (no *body* presents it) I believe, `likely`.
  - Third this sitting of a cover that names the wrong coverer. Fix: name the true premise at the claim site, or keep
    the probe as the row.
- **NOTE-1:** the census ran on the pre-merge head, as disclosed; the three witness rows were re-checked after the merge.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. **Not exercised: Q8** (`injective.rs` is about 40k lines;
I read `corner_of` → `reading_in` → `present_curved` end to end, not the file).

- **S1** `injective.rs:7778-7793`: `Corner` now carries four mutually exclusive flags (`alone`, `run`, `lens`,
  `both`) as bools. `reading_in` dispatches on them by early returns whose order is load-bearing (`lens` before
  `both`). An enum would make the exclusivity a type, and `bothone` shows a mis-set flag compiles. `likely`.
- **S2** `injective.rs:7904,7927`: "the arc of lower key, so the reading does not depend on order" is spelled twice in
  one function, in two arms. A third kind of corner will copy it a third time. `likely`.
- **S3** `injective.rs:1986-1988` (`Along::params`: "its one edge's carrier") is stale now that `present_curved` builds
  a two-edge `Along` with `e`'s params. The argument that no separator reads them across two edges (`On::holds`) lives
  only in the PR body, not at the claim site (Q4/Q5). Look also at `Along::stops` ("the side's one edge"). `likely`.
- **S4** `injective.rs:8534` vs `:9982`: two spellings of "which way the loop traverses an edge at an end"
  (`plus == (end == Finish)` and `plus == (end == Start)`). They may want one helper. `unsure`.
- **S5** `injective.rs:8490-8497`: the cover paragraph was written in the head commit, after the code (Q2). It asserts
  an unprovable negative ("no row reds it alone") and is false at unit level (MINOR-1). It is the same class as the
  covers 8159, 8188 and 8190 disclosed: a cover argued in prose and never built. Sweep the other "stated defence"
  paragraphs for the premise they omit. `sure`.
- **S6** Q3: `two_shared_arcs_the_loop_runs_two_ways_round…` and `two_shared_arcs_of_two_circles…` assert only "not
  `Of` with two edges". Any refusal, or a presentation that breaks outright, passes them, so they cannot tell a correct
  decline from a broken one. My probes share the shape. `likely`.
- **S7** Q6: `g1v`, `g1w` and `oneway` red unit fixtures only. That is 8142's P2 class, and the PR cites it, but it
  schedules no row for these three guards specifically. `unsure` whether the class row's scope covers them.
- **S8** `injective.rs:6681-6704`: `both` is recomputed inside the per-axis loop, and `past`'s filter became a
  three-term predicate (`(conic && !both) || run`). That reads as a patch on the old shape, not how I would write it.
  `unsure`.
- **S9** `.config/nextest.toml:36`: the slow-set timing is a hand-written number, updated by hand from 2.9 s to 4.8 s,
  with no bar that goes red when the walk grows. The three rows nearly doubled (105 → 172 s dev). `unsure`.
- **S10** `crates/topo/src/injective.rs` (measure branch only): the measure branch's merge drops `both_arcs`' doc
  paragraph. It is harmless since never merged, but a census on that branch reads a doc that differs from the PR's.
  `unsure`.
