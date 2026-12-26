# Review: PR 11533, `quad/area-refines`

Repo evgunter/cad. Review the frozen head c889b729b4c0264286cb5dbb5fb6de73ddfc476a against its merge base with main.

Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is the second half of your job and binds you), `memories/review-and-dependency-policy.md`, `docs/prompts/ci-and-merging.md`, `memories/agent-lane-operations.md` ("Builds"). Then the PR's body, `docs/DESIGN.md` `[tolerance.measure]`, and the diff.

The PR makes a question about a volume refine a spline face's area where its answer waits on one, by one area rule for every spline lane, and ranks area and flux work in one measure.

You did not write it, and another reviewer works on the same head. Do not look for their branch, directory or comments, and disclose any glimpse. Post nothing on the PR. Do not name your model in the report or in a commit, and add no Co-Authored-By trailer.

**Try to falsify, by programs that you write and run** (exact or high-precision arithmetic of your own, not the kernel's own readings held against each other):

1. `RegionPart::covered` holds the region's area in a cell for every closed polygon: self-touching loops, holes, chords on a cell's side, near-vertical chords.
2. A cell with no boundary piece in reach is wholly in or wholly out (the half-cell test on the winding integral).
3. The once-a-block lune charge in `Sum::read`, `|wound| + 2·off`, bounds the density over every point where the polygon and the face differ.
4. The mean distance (a quarter of the cell's side) is a sound pad where the density is only Lipschitz, and at the point that the rule really evaluates at, which is rounded.
5. `ClaimRound::waits` never sends a claim to flux alone where a narrower area could decide it.
6. Dropping blocks by `worth_beside` neither stops a walk early nor makes its spend depend on how a surface is cut into faces.
7. Keeping the narrower flux and the narrower area from different rounds (`FaceRun::advance`) is sound, also after a face is derived again about another point.
8. Nobody pays for a tighter area than the question needs, and no body measures materially slower than on main. Time several real bodies on both, one of them `rim_back_on_the_plate` at 2e-6 repeatedly: the author saw 12.7 s against 17.1 s for equal work and took it for noise.
9. No wide area is left that a volume's question waits on and no round narrows. Look for a lane or a face kind that the change missed.
10. The 12 rows closed are each really answered, and the tests deleted with the old rule leave no property unguarded.

These claims are what the author and the dispatcher believe. Correcting them, or this brief, is part of the work. Plant faults of your own in the new rule and see whether a test goes red. Where you look hardest beyond the claims: `area_blocks.rs` as a new module (does it leave a second home for anything it replaced?), and the walk's ranking in `topo::props`.

Do not re-run the suites that the PR body says ran. Use only builds that your probes need, one large compile at a time under `local-scripts/with-build-slot.sh`, with a target directory of your own outside any checkout.

**Report** (at most 200 lines): a verdict (APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT); MAJOR, MINOR and NOTE findings, each with `file:line`, whether it was demonstrated by running something or read, and a confidence; each claim above with what you ran and saw; ratings from 1 to 5 with a line of evidence for idiom and structure, test quality, and honesty of docs and comments; deviations from the row that the PR does not disclose; what using the change on real bodies showed; and the `## Style` section. Commit your probes to a branch of your own, named with a random suffix, and name it only in the report.
