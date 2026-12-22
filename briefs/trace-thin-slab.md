# Trace: the thin slab's end faces refuse since PR 8408 (P1, main red in the slow set)

Read `briefs/_common-1222.md` on `embed/w3-briefs` first. Branch: `embed/thin-slab-trace`, cut from `origin/main`. Row: `work/embed/main-red-a-thin-slabs-end-faces-refuse-at-f64-in-generic-poses-since-pr-8408.md`; read it in full, with its later entries. Read also `work/embedcorner/a-slab-whose-cap-and-thickness-are-both-near-k-eps-spends-the-pair-budget-at-its-end-specks.md`, if it is still open.

**Measure, in this order.** The row is
`cargo nextest run --profile ci -p sweep --ignore-default-filter -E 'binary_id(sweep::all) & test(a_thin_slabs_end_face_is_read_whole::)'`.
1. On `origin/main`: the exact list of refused verdicts, with each refusal's full payload (the engine refusal, the two faces, the part, the bound against the band).
2. On `origin/embed/rest-trim-bound` (PR 9713: placement decides at the trim's certified error) and on `origin/embed/rest-head-strata` (PR 9718, stacked on it). Both are about to merge. If either clears it, say which change does, shown by reverting that change alone, and stop there: that is the answer.
3. For what still refuses: which ask of PR 8408's refuses (part, wholeness, or the walk), on which part, at which cut, and what the true distance is, from an independent closed form of the slab. Decide between three cases, with evidence: the body truly has a part within the band, so the row's expected list is wrong; the ask's bound is loose, and you name the term; or the walk runs out, and you say on what.

**Repair** only if step 3 finds a loose bound with a local fix that changes no ratified sentence. Build it with rows and mutants, and hold the head for review. Otherwise report the finding and the choices. Do not edit the row's expected verdicts without the closed form that proves them.

Put the findings in the row on your branch. No probe code stays in the source tree; name the branch or patch that holds it.

**Marker**: `THIN SLAB <head>`.
