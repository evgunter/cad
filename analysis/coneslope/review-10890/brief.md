# Review brief: PR 10890, a cone stores its slope

You review one unit of a B-rep CAD kernel in Rust: repository `evgunter/cad`, draft PR 10890, branch `coneslope/slope`, FROZEN HEAD `fa3cb5ad84db3714722d835bcd81d1da8bdc9a2a`. Work in your own checkout, detached at that commit, and review that commit only, whatever is pushed after it.

Read first, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md`, which is binding and is the second half of your review; the PR's body and comments (`gh api` REST only; `gh pr` does not work here); the rows `work/coneslope/the-cone-stores-its-slope.md` and `work/coneslope/a-cone-partners-sine-is-a-root-of-one-less-its-squared-cosine.md`; and C9 in `crates/geom-brep/README.md`. The body was written before the last two code commits (42483688e9 and 33996d6888) and is being brought up to date. A gap between it and those two commits is known and is not a finding.

## The unit

`Surface::Cone` stored its half-angle `α`. It now stores its slope `k = tan α`, behind `geom::ConeSlope` with one mint, by a ruling of Ev's (PR 7326). A producer that knows the ratio states it. The sine and cosine come from `k` by algebra. An angle comes in and goes out by one named conversion each. The two later commits read the pair in double-double (`Real::slope_sin_cos`), try every tied start in the clearance search's `coincidence`, and seek a cone's lean on the ruling that leans the most.

## Claims to falsify

The dispatcher and the author believe these. Treat each as a hypothesis, check it against the tree, and report a correction as a finding.

1. Nothing but the representation moves: for every cone a user could build before, each verdict, volume and certificate is what main gives, or differs by rounding alone. Every place where an answer does change is in the body or in those two commits.
2. No reader takes the slope for an angle, or an angle for the slope. That includes fixtures, tests, the viewer, the editor, the Python surface, docs and `demos`.
3. No producer that holds the ratio goes through an angle, and no reader of a cone takes a transcendental at any scalar.
4. The mint refuses what it should and nothing else. The same points refuse at every scalar (`f64`, `Interval`, `Dual`, `Sym` and the rest). What the old half-angle mint admitted is still admitted, unless the body says otherwise. `2^511` is the right ceiling, and no reader overflows or underflows below it.
5. `Real::slope_sin_cos` keeps the error bounds that its docs state, at `f64` and at `Interval`, over the whole range of the mint and at the edges of the double-double's range. The `Interval` reading always encloses the truth, and is monotone where it says so. The derivative at `Dual` is right, and `Sym` numbers it as `f64` does.
6. Every rounding bound and width ceiling that changed (26 to 28 in one place) is derived and true, and none was raised only to make a row pass.
7. The comparison of two openings by `(k − l)·cos α·cos β`, with its lever, decides as the difference of angles did, needles and nearly flat cones included.
8. `Real::cone_foot`'s exact numerator is right at the apex, on the axis, on both nappes and at extreme slopes.
9. STEP import and export round-trip as the body measures, refuse the angles that they refused before with the file's own number, and no file in the corpus reads otherwise.
10. The tied starts in `coincidence` and the lean's new candidate only choose where a search begins: they cannot turn an undecided answer into a decided wrong one, and their cost is small.
11. A user's words are right: the refusals name a slope where they mean one, the Python tag's change is complete in the stubs and the docs, and stored documents that hold a cone still load.
12. Every pinned number that this unit re-read is nearer the truth than before, or as near, by arithmetic that does not use the kernel.
13. The new rows go red when what they name breaks.

## How

Execute; don't only read. Write probes, run mutants, and compare with a build of the merge base where a claim is about main. Take volumes and distances from arithmetic that doesn't use the kernel. The values of ε under test are 1e-6, 1e-9 and 1.37e-12 (`CAD_TOLERANCE_EPS`). The author's suites need not be rerun whole.

Another agent works on this machine (4 cores, about 15 GB of memory, limited disk). So:
- every compile and test run goes through `local-scripts/with-build-slot.sh -- <cmd>`, with `CARGO_BUILD_JOBS=2`, and waits its turn;
- your target directory is your own, outside your checkout, and you delete it when your report is done;
- look at `df -h` before a second full build, and delete nothing that is not yours.
No tool call runs longer than 10 minutes: put long commands in the background with a log.

You change nothing on the unit's branch, open no PR, and post nothing on GitHub. If you have test rows worth taking, commit them on a branch named `coneslope/review-10890-<a word of your own>` and push it, with no Co-Authored-By trailer. Until your report is delivered, don't fetch, check out or read any other review's branch, checkout, scratch files or notes. If you see one by accident, say so in the report. Don't look for who or what wrote the code, don't read `analysis/opus-first/`, and don't name your own model anywhere.

## The report

One message, when you are done:
- a verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- the findings, numbered: MAJOR (wrong or silent answers, a lost guarantee, a false claim of substance), MINOR or NOTE. Each has a `file:line`, a confidence (sure, likely, unsure), its class (code, test gap, contract or API, docs), and whether it is DEMONSTRATED (by what) or BY-INSPECTION;
- each of the thirteen claims in a line: held, broken or not checked, and by what you ran;
- deviations from the ruling or the row, with silent ones marked;
- the style half: its questions exercised, and its findings;
- three ratings from 1 to 5 with a line of evidence each: idiom and structure, test quality, honesty of docs and comments;
- what you ran, what you did not, and when you started and ended (UTC).
A finding with no failing case is worth sending. So is a clean result.
