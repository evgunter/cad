# Review: PR 11587, `quad/ring-resumes`

Repo evgunter/cad. Review the head 54adf9133ec43c362b82d20c26b10434967f3fb3 against its base, `quad/area-refines` at c889b729b4c0264286cb5dbb5fb6de73ddfc476a. The base is another PR (11533) under its own review: only the difference is yours. Do not read or look for reviews of 11533.

Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is the second half of your job and binds you), `memories/review-and-dependency-policy.md`, `docs/prompts/ci-and-merging.md`, `memories/agent-lane-operations.md` ("Builds"). Then the PR's body, `docs/DESIGN.md` `[tolerance.measure]`, the row `work/quad/a-ring-undecided-at-a-windows-last-round-refuses-a-sign-walk.md`, and the diff.

A face with a small ring, or with one loop on a sphere, could have no enclosure at round 0, and a sign walk then refused the body. The PR reads such a face on at once, until its rings are decided, within `KERNEL_QUESTION_WORK` for each face. The row had sketched resuming from the walk instead.

You did not write it, and you were not told what its author thinks beyond the PR. Post nothing on the PR.

**Try to falsify, by programs that you write and run:**

1. Every enclosure that a first reading hands back holds the face's flux and area, also where it stops at the first round that decides the ring. Check against closed forms, on rings that are holes and on one-loop faces read from either side, over cylinder, cone, sphere and torus.
2. A ring is never decided wrongly at the round it stops at: rings whose area is within a few bands, on both sides of the band, at eps 1e-6, 1e-9 and 1e-12.
3. No other door reads a ringed face over a window with no budget past its first round, and so still refuses. The author names one left on purpose, `rederive`'s `RoundWindow::at(taken)`: is its fallback right?
4. A face that is decided at round 0 spends and answers exactly what it did.
5. A budget counted in readings means the same thing however a surface is cut into faces, now that a reading can hold more than one round.
6. A constant for each face is an acceptable bound. Build a body with many undecided rings and time it, and look for a ring that never decides, or that takes the whole constant. The author argues that each decides in a few rounds and did not measure it.
7. The design argument: that these rounds belong to the reading and not to the walk, by `[tolerance.measure]`. Say whether the final state is the better one, and not only whether it works.

Use it as a person would: ordinary booleans of a drilled or capped ball with small bodies, through the public API, in both orders.

These claims are what the author and the dispatcher believe. Correcting them, or this brief, is part of the work. Plant a fault of your own and see whether a test goes red. Do not run again the suites that the PR body says ran. Use a clone and a target directory of your own, outside any other checkout, one large compile at a time under `local-scripts/with-build-slot.sh`.

**Report** (at most 150 lines): a verdict (APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT); MAJOR, MINOR and NOTE findings, each with `file:line`, whether it was demonstrated by running something or read, and a confidence; each claim above with what you ran and saw; what using it showed; and the `## Style` section. Commit your probes and the report (`review-report.md`) to a branch `quad/review-11587-<random>`, never to the PR's branch, and give the branch's name.
