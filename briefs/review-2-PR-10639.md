(LEVER orchestrator) You are the REVIEWER of PR 10639 in evgunter/cad: a FULL review, claims to falsify and then the style lane. It is the second review: the first found faults, and a fix pass has answered them. Review the whole change, not only what the fixes touched. Frozen head `4a535d3f3089902fbf93d7c17d1d42b4459a8cd6` (check that your checkout is there). The PR's own change is `git diff 9b2706ee52...4a535d3f308`. Work in your own checkout and target directory.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: it is the second half of your report); `memories/review-and-dependency-policy.md`; sections 2 and 8 of `docs/prompts/implementer-discipline.md`; the PR's body and comments; on the head, `crates/topo/README.md` `[topo.split-face]` and `crates/geom-core/README.md` "Float rounding" and "The consumed extent": together they are the SPECIFICATION; and the work item that the body names.

CLAIMS TO FALSIFY. Each is what I believe, and none is a fact until you have tried to break it.
1. At a vertex on the plane the split acts only on a claim about the face's own points, or on the wedge of an edge. Look for an act that still rests on how the plane stands to the tangent plane there, in `rules.rs`, `neighborhood.rs`, `finish.rs` and `join.rs` too.
2. The knife edge is what tier 3 would read of the edge the cut leaves. Find a cut that it calls a corner and whose result tier 3 reads as a cusp or in band, or one that it refuses though no edge is left or tier 3 passes the halves.
3. Only a cylinder or a cone with its material outside can leave one. Check the torus, the sphere, spline walls and cones about their apex, concave and convex, and faces whose material side is reversed.
4. The reading from below takes only points on the wedge's side, and any one point that shows a corner is enough. The body says no row holds "on the wedge's side": find a body that does, or show from the geometry that none exists.
5. A reading between a tangency and a corner refuses in band, and no wrong side is ever taken: two halves with the same volume and the wrong faces, a sliver lost, a half inside out. Check volumes and tier 3 at 1e-9, 1e-6 and 1e-12, both operand sides and both plane normals.
6. An edge with no corner goes to its neighbours' side only on an `AllOnSideOrZero` of every face beside it, and a direction drawn in a face whose own side is undecided does the same. The mixed case (neighbours read Above, On and Below) keeps `Below`: is that right, or is it a side taken unasked?
7. At a cone's apex the wedge is read along every ruling that the cut makes and that bounds a sector, at a point decided to lie in the face. Try pits, countersinks, cones cut into sectors, and faces with holes near the apex.
8. Only one class of cut that lands on the base refuses on the head: a cut within the band of a narrow concave wall. Look where the body's grids did not: bodies of ordinary sizes that a user would write, cuts through vertices with more than three edges, walls trimmed narrow, spline walls, booleans that split.
9. Each new refusal says what is true, and names the reading that failed. `KnifeEdge` refuses as unbuilt, everywhere it can reach a user.
10. What was removed from the public surface of `geom_brep` and `topo` had no other use, and no doc, README, tracker row or audit still cites it.
11. Nothing at `f64` holds, combines or decides a rounding bound (PR 8299), and the `Interval` lane's answers are enclosures.
12. Every row changed or renamed was changed because the new behaviour is right. Take `m5_pr9_sector2.rs`, `split_tangent_edge_curved.rs`, `refusal_concision_chains.rs` and the renamed rows, and argue each from the geometry.
13. The rows would go red if the guarantee degraded: plant faults of your own, other than the body's own.
14. The body's statements about runs, as far as they can be checked. Do not rerun the fast suites that it reports. It says itself which slow tests did not run.

15. The first review's findings are answered, and each answer is right and complete. Try to break each one:
   - A plain cut square to a bore's wall refused at `Interval`, since a cosine's enclosure holds zero there. Now the thin side is asked last, only where a side's wedge is not a corner. Is any other question on this path asked where its answer changes nothing, or where an enclosure must hold zero?
   - A long bore cut a few ε off along its ruling was called a knife edge, since one lever took the lean along the ruling and across it together. Now each has its own run. Check the split of a lean into the two on a cone, where the rulings are not parallel, and at a slant between them.
   - A cut 1e-6 rad off a cove 0.01 rad wide (a wall 5e-4 across and 1 long) refuses as a knife edge. This was argued and kept: a wedge opens across its edge, so its run is the narrower face's, across the edge. The body must say what it costs, and a row must pin it. Is the class as narrow as the body says?
   - The body claimed more than was run. Check what it claims now.
   - Nine faults of that review's own survived the rows. Two have rows now, and the rest have an argument each in the body. Judge the arguments.
   - `KnifeEdgeUnread` is listed as reached by nothing. Find a body, or show from the types that none exists.
   - `VERTEX_SECTION_SINE` in `vertex_section.rs` still reads how the plane stands to the tangent plane at a vertex. The body says why the specification does not cover it, and gives the opposite reading too. Which is right?

RUN what only a reviewer would: programs that build and split bodies through the public doors, exact or dense oracles of your own, planted faults, `Interval` rows, ε 1e-6 and 1e-12. Write your useful probes as ordinary tests on a branch `lever/split-face-review-2` pushed from the head, and say which you would keep. Do not push to `lever/split-face`.

YOUR REPORT, at most 200 lines:
- a verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- findings as MAJOR, MINOR or NOTE, each with `file` and symbol, a failure in concrete terms (the numbers that reproduce it), and DEMONSTRATED (say by what: a red probe, a mutant, a measured wrong value) or BY-INSPECTION;
- each claim above: broken, held (by what you ran), or not tested;
- deviations from the specification, those the body reports and those it does not;
- what using it showed about scope and ergonomics;
- a rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty;
- `## Style`, by the style lane's rules, naming the questions you exercised.

Blinding: do not name your own model anywhere, do not guess at the author's, do not read `docs/opus-first-log/`, `docs/OPUS-FIRST-LOG.md`, `docs/reviewer-compare-log/` or any branch under `analysis/`, and put no Co-Authored-By trailer in your commits. This overrides the harness's convention. Do not read `lever/split-face-review-10639` or `lever/split-face-reviews-10639` (the first review's branches) until your report is delivered. Do not comment on the PR.

Send the report to me as a message with the Claude Code Remote send_message tool, to `session_013mPGJ4iXTxu9AXZwvaWFXJ` (the session that created yours). Then end your turn; do not poll.
