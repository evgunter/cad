# EMBEDCORNER: fix pass for horn-far-corner (PR 9614), 2026-12-20

Review: `review/horn-far-corner.md` on `origin/embedcorner/review-horn-far-corner` (`ce59eb0f33`), of head
`95347eee9d`. APPROVE-WITH-FIXES, 0 MAJOR, 2 MINOR, 7 NOTE. Common terms: `briefs/fix-common-1220.md`.

This PR merges before PR 9617 (`embedcorner/horns-tip-to-tip`); 9617's lane fits to it afterwards. Do not
merge 9617's branch and do not touch the wedge 9617 adds.

## TAKEN
1. **MINOR 2 (`injective.rs` near line 14358).** The "(3) refuses no face" argument says `O′` rises from
   `V′` wherever it is in `R`, for every `O′`. That is `leaves_line`'s fact only; an `O′` tied at `V′` is
   read by `lens_leaves`, a bend decided past the band. Correct the argument so it covers both readings,
   or narrow the "guard of form" claim to what is shown. The cut's soundness does not rest on it.
2. **Claim 3's premise.** A wall beside can end at an admitted vertex in reach (`F` or `F′`). If the doc
   at guard (2) says walls beside have no vertex in reach, correct it; soundness does not use it.
3. **The gate measure is dated** (about 3.4k lines of `injective.rs` behind main, default ε only). Say so
   in the PR body, and add a line to the open EMBEDGATE re-measure row if one exists (look under
   `work/embedgate/`), naming this PR's witness cells as owed `Embedded` on the next gate merge. If no
   such row exists, say so in your report; do not file one in another program's directory.

## YOUR CALL
The other NOTEs and the style findings: take every *sure* finding; take or argue down the rest in a line
of the PR body. Do not chase main's slow-set reds or the fuzz hit the review names; they are not this PR's.
