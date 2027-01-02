# Review: PR 12542, `quad/lune-pad-at-its-box`

Repo evgunter/cad. Review the head e6096d9b1e330bdc97ccbc7d72b117dc9ae0efab against its merge base with `main`. One tracker row may still be added on top of that head; the code is frozen.

Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is the second half of your job and binds you), `memories/review-and-dependency-policy.md`, `docs/prompts/ci-and-merging.md`, `memories/agent-lane-operations.md` ("Builds"). Then the PR's body and comments, the two rows that it closes, `docs/DESIGN.md` `[tolerance.measure]`, and the diff with the code around it (`crates/geom-brep/src/props/quad/trimmed.rs`, `net.rs`, `cells.rs`).

The volume of a trimmed spline wall is a chord polygon's sum, with pads for what the polygon leaves out. A pad was levered by a bound on the flux density over the whole knot span; it is now levered by a bound over the lune's own box. The pads were loose and are now close to what they pay for, so **a term that the slack used to cover is now a wrong certified volume**. That is the thing to look for.

You did not write it. Post nothing on the PR.

**Try to falsify, by programs that you write and run:**

1. `Breaks::over` and `Chart::over` hold the chart's point, tangents, normal and flux at every parameter of the box, in exact arithmetic: both kinds of wall; boxes on, across and a few ulps beside a knot; knots of every multiplicity up to full, where the derivative jumps or the chart is torn; boxes of no width; boxes at and past the domain's ends; weights far apart.
2. Every pad still pays for what it stands for, now that the slack is gone. Take the error terms one at a time (lune, vertex connector, sliver, gap, envelope, metric rates, closure, rounding of each sum) and ask for each whether the box that levers it holds all that it has to hold. A chord whose lune leaves its box, an edge's envelope that leaves the trim box, and a column that starts below the trim box are places to begin.
3. Every bracket holds the closed form. Body by body, on trimmed polynomial and rational walls, with pads as tight as the lane can make them and at eps 1e-6, 1e-9 and 1e-12. The body says that one bracket's middle is off by 0.98 of its half-width: is there an input where it passes 1? `the-honesty-pad-widens-to-nearest-so-its-bracket-can-end-inside-the-sum` is open and known; say whether this PR makes it reachable.
4. The envelope pad `L·env·(sup|S| + env)` is right, and `off_chart` is the right distance.
5. No reading is wider than it was for either kind of wall, and no measurement costs more rounds or time.
6. `area_cell` still reads the net's hull. Is leaving it sound, and is the area's enclosure unchanged?
7. The two rows' "Done when" are met by what the PR shows.

Use it as a person would: booleans of thin and thick rods with lofted walls through the public API, in both orders.

These claims are what the author and the dispatcher believe. Correcting them, or this brief, is part of the work. Plant a fault of your own and see whether a test goes red. Do not run again the suites that the PR body says ran. Use a clone and a target directory of your own, outside any other checkout, one large compile at a time under `local-scripts/with-build-slot.sh`.

**Report** (at most 150 lines): a verdict (APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT); MAJOR, MINOR and NOTE findings, each with `file:line`, whether it was demonstrated by running something or read, and a confidence; each claim above with what you ran and saw; what using it showed; and the `## Style` section. Commit your probes and the report (`review-report.md`) to a branch `quad/review-12542-<random>`, never to the PR's branch, and give the branch's name.
