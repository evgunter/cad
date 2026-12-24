# Review: PR 10551, no spent cap picks an answer

Common brief: `briefs/reviewer-common.md`. Verification follows `docs/prompts/ci-and-merging.md`: run what can tell you something. Frozen head `af7d1913e689f40f44441c19732045d00011295d`, merge base with main `9db3a5d222632ea1e92bc41c9412f530b4886f2b`. Row: `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`, units 2 and 3. Implementer's brief: `briefs/no-cap-picks-an-answer.md`; the owner then widened it to every cap that the runs show, and left the sites found by reading alone to unit 6. Text: `docs/DESIGN.md` `[failure]`; PR 10010's body (decision 2) is where Ev agreed to it.

**In one line.** `carrier_image` used to fit an image twice where its path lands on a side of the wall's rectangle, first without breaks and, once that had spent its rounds, with them. Now a span that misses at a landing takes its break in that round. Thirteen other bounds say in their docs that they are part of the construction, and one has a constant of its own.

## Claims to falsify

1. **`IMAGE_ROUNDS` and `IMAGE_KNOTS` pick no image any more.** Whatever answers at two sizes of either answers with the same bits.
2. **Nothing that built before refuses now.** This was counted over the suites' inputs only, and it is the claim that matters most. Look for an input outside them: build the old file beside the new one and fuzz. A path that grazes a side by from `1e-16` to `1e-6` of the chart, in and out; one that runs along a side and leaves it twice; one that lands near a corner; one that lands beside a knot line of the wall or on a seam; ε at 1e-6, 1e-9 and 1e-12. A refusal that is new, or an image with many more spans, is a finding.
3. **Several breaks crowd together at a graze** (9, down to `6e-12` of a radian apart, in `a_fan_mev_rebases_…`). The author says that the old second build would have done the same. Is the number bounded by anything but the caps? Is every reader of an image sound on spans that short: the speeds, a split at a parameter between two of them, the trim's pieces, the mesh's chords, a STEP file? `CREASE_SNAP` is `1e-13` of the unit interval.
4. **A new C⁰ break costs no reader anything.** The author names a wall's knot lines and seams as breaks that readers met already. Check a reader that differentiates an image, or that takes it to be smooth inside a span or an edge.
5. **Each of the thirteen docs is true of its bound**: what the code does when it is spent is what the doc says, and the bound is no cap in DESIGN's sense. Is one of them better mended than excused?
6. **`REGULARITY_CELLS` is every use of the regularity sweep's budget and no other**, and nothing else in `spline_implicit/sweep.rs` changed but the constant and its layout.
7. **DESIGN's *Not yet* says only what is left**, and the row's entry for unit 6 names every site that the reading found. Neither says more than the runs and the reading show.
8. **The new row pins the change**: it is red with the old choice put back, and with a mutant that takes the break only from a later round.

The rest is yours: the style lane, and whatever the diff shows you that this list does not.
