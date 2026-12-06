# Review: square-to-both t + far-side hull bridge (PR 8450)

PR https://github.com/evgunter/cad/pull/8450. Review the frozen head `a791453f24`; tier: dual.
Discipline: `briefs/review-common.md` on this branch binds.
Row: `work/embedchart/a-run-turning-square-at-its-vertex-is-signed-by-no-separator.md` ("## Design revised", unit 2). Unit 1 is PR 8377; see the "## Closed" note on `work/embedchart/a-cell-past-a-vertex-only-by-the-faces-own-box-reads-the-curve-continued.md`.
Measure branch: `embedchart/square-run-t-measure`; the record is `measure/embedchart-square-run-t.md`.

## What it claims

**Part 1** (`graph_of`, `square_to_both`).
- At a run, t is unit(leaving_x × leaving_y), oriented along the shared edge's tangent at V.
- It falls back to the carrier's direction where either face has no zero side, the two are parallel, or the result is square to the edge.
- graph_slope, graph_run and sign_on re-read every premise for any t, so t is a choice.
- A re-pin: the_graph_does_not_run_on_along_an_edge_that_turns_back_along_t. Its kinked reflex corner is now signed by graph_of.

**Part 2** (a separate commit; `corner_extreme`, `PastVertex::to`). Where O reads beyond vc on the far side, (d) is read over hull(vc, O's reading). The claimed argument: the strip and the band between vc and O form one boundary-free region on O's non-face side, so they are outside the face, with no concession. The strip side stays refused (`short_of`).

**Measured.**
- Fat bar 185/80 → 191/74 (part 1); part 2 moves no ask.
- Tie bar 7/3 throughout; its 3 are pinned refusing.
- Tour walk 82/85, identical.
- Part 2 recovers 198 tie-bar stops.

## Probe hard

1. **Part 1, "t is a choice".**
   - Verify that graph_slope, graph_run and sign_on really re-derive every premise from t, and that no caller assumes t is the carrier direction (e.g. a column frame, an Along's orientation, a stop's side, PastVertex's `high`).
   - The kinked reflex corner is now signed. Check that certificate on its own terms: a reflex corner is where a wrong sign hides.
   - Check the fallbacks at a degenerate cross product (near-parallel leaving directions, 1 ulp from parallel).
2. **Part 2 soundness.** Attack the "one boundary-free region" argument.
   - Is the band between vc and O really empty of boundary? (d) over the hull covers it, but does O itself cross the band near V?
   - Is O's non-face side the side the strip lies on in every case (convex corner, periodic copy, torus parallel)?
   - Try O 1 ulp beyond vc, O far beyond, and O on a curved frame.
3. **Part 2 earns its keep?** It moves no verdict. Is its added surface justified by the 198 stops, or should it wait for a body that needs it? Give your view; the orchestrator decides.
4. **Row strength.** The three sweep rows are in the slow set (the pose row ran 730 s at opt-level 0). Do the PR-gate-visible rows catch a regression of square_to_both? Re-run at least the three listed mutants, and find one that survives.
5. **The new P2 row** `a-square-run-is-signed-as-built-but-refuses-turned-moved-or-mirrored`. Is the "exact-zero direction test" suspicion plausible? Is a pose-dependent certificate a soundness smell (non-dyadic as-built Embedded, turned Departure)? Or is it only fail-closed?
6. **Couplings.** Every graph separator at a run now reads a different t, and corner_extreme returns O's reading. Check the PR 8188 O-copies hazard note.
7. **Docs, style, territory.**

Probe on `embedchart/square-run-t-review-<A|B>`. Do not push to the PR branch, merge, or comment on GitHub. Report via send_message to "@parent" with findings ranked BLOCKER / MAJOR / MINOR / NOTE.
