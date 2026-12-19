# EMBEDCORNER: fit PR 9516 (horn-beside-vertex) to main after 9513, 9515 and 9520, 2026-12-19

PR 9516 (`embedcorner/horn-beside-vertex`, head `f105107f3f`, fix pass done, `gate ok` green) was
reviewed and fixed. Since then PRs 9513, 9520 and (by the time you start) 9515 merged to main.
Common terms: `briefs/fix-common-1219.md` (and `briefs/duet-common.md`); lane name
`horn-beside-vertex-fit`.

## What to do
1. Merge `origin/main` into the branch (merge only). Expect:
   - a text conflict with 9515 in the `lens_reading_rows` test module and maybe `.config/nextest.toml`
     (keep both sides; a slow-set filter list joins its terms with ` |`);
   - no text conflict with 9520 but a type error: 9520 changed `LensVertex::tied`'s signature, and
     `horn_graph` calls it with the old five arguments (E0308).
2. Fit `horn_graph` (and any other caller this PR adds) to the new `LensVertex::tied`. PR 9520's
   body says which end a caller must ask and why (`gh api repos/evgunter/cad/pulls/9520 --jq .body`);
   follow it and say in a comment at the call which end you ask and why. Change nothing in 9520's
   code unless the fit cannot be made otherwise; if so, stop and report instead.
3. Show the choice matters: a mutant asking the other end, and a row (existing or new) red under it.
   If no row can red it, say so with the argument.
4. Run `topo`'s `injective::` and `tied_vertex::` rows locally (build slot), push, and poll the PR's CI
   until `gate ok` concludes. All of this PR's own rows and the body row must stay green.
5. Run the conic-centre census on the head as the common terms say. Update the PR body with a short
   "Fitted to 9520" paragraph and the mutant line.

Your final message: the new head, `gate ok`'s result, the end the call asks and why, and the mutant
result.
