# EMBEDCORNER: fix pass for thin-face-cap (PR 9513), 2026-12-19

Review: `review/thin-face-cap.md` on `origin/embedcorner/review-thin-face-cap` (`aa4e5f6c31`),
of head `ce13e117f9`. APPROVE-WITH-FIXES, 0 MAJOR, 5 MINOR, 7 NOTE. Common terms:
`briefs/fix-common-1219.md`.

## TAKEN
1. **M1: a row that reds the `Vacuous`-before-convexity mutant.** The reviewer's search found 274
   `Vacuous` cells holding face points under it (run 50490721325). Turn that search, or a small
   deterministic part of it, into a `topo` row that goes red under the mutant.
2. **M2: the factor 2.** Cite at the claim site (`injective.rs` near 8617–8650) the row that guards
   it from below (the slow-set body row the reviewer reproduced with mutant 8). Say in the comment
   that the factor is measured, not derived. If a row can pin it from above at reasonable cost, add
   it; otherwise say in the PR body that nothing pins it from above and why that is safe (a larger
   factor only asks the arm of wider faces; say whether that can certify wrongly).
3. **M3 and M5: the text.** Correct the sentence that a face up to twice the band is one
   `Local::of` never thins, and make the `present_plane` doc and the two rows' docs say twice the
   band, as the code does.
4. **M4:** the specks row cites the slab file under `crates/topo/tests/`; it is in
   `crates/sweep/tests/`.

## YOUR CALL
NOTEs and the `## Style` findings: take every finding the reviewer marks *sure*; for the rest, take
or argue down in a line of the PR body. The reviewer's claim-6 coupling check was by trial merge
only; nothing to do here.
