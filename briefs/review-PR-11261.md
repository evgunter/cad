(LEVER orchestrator) You are the one REVIEWER of PR 11261 in evgunter/cad: a FULL review, claims to falsify and then the style lane. Frozen head `4232ec8ed89` (check that your checkout is there). The PR's own change is `git diff origin/main...4232ec8ed89` (12 files, mostly `crates/editor-core/src/eval/measure.rs` and `crates/geom-brep/src/carrier_pose.rs`). Work in your own checkout and target directory.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: it is the second half of your report); sections 2 and 8 of `docs/prompts/implementer-discipline.md`; the PR's body and comments; `crates/geom-core/README.md` on levers, extents and the table of claims; ERROR-DESIGN's E3 and the CHECKS page's text on measures; `crates/geom-brep/src/extent.rs` on `ExtentBall`.

CLAIMS TO FALSIFY. Each is what I believe, and none is a fact until you have tried to break it.
1. The reading does not depend on where a sketch is drawn or where a carrier stores its origin: same faces, same number (within ε) and same verdict, for every pair of kinds that `distance` and the at-rest checks read (plane, cylinder, sphere, cone or whatever else `Carrier` admits, and a bare pose against each).
2. The ball holds its whole face, and the enclosing ball holds both, at `f64`, `Interval` and the duals: faces bounded by curved edges whose middle bulges past the corners, faces with holes, a face with one vertex or none (a whole sphere or torus, a seam), a face that a boolean trimmed.
3. **The mean of the corners as the centre.** A user sees a number read there. It is not intrinsic to the face: an edge split in two moves the mean. Say by how much the number or a verdict can move by that, whether two routes to one solid can now disagree on parallel or not, and how loose the radius gets on a face with its corners bunched at one end. Is there a centre that is as differentiable and does not move so?
4. A number is reported only where the two faces are parallel to within ε over both, and it is then within ε of the separation at every point of either face, for faces side by side and far apart along the plane, and at ε 1e-9, 1e-6 and 1.37e-12.
5. The body lets two far ends differ by up to 2ε, and calls that consistent with E3, "constant separation across the faces". Is it, by E3's own words? If the text has to say more, say what.
6. No measure that read on main refuses now or reads another number past ε, other than those that the body lists. Look at ordinary parts: long thin plates, a pin in a long bore, a small boss on a large plate, faces of very different size, a part placed far from the origin, a chain of measures that feeds a dimension.
7. Where two axis poses act on a definite sign from above, nothing got worse than on main. The defect itself is filed and is not this PR's.
8. The derivative survives at `Dual` and `Dual<Interval>` for every pair of kinds, and it is right: check against a difference quotient.
9. At `Interval` the answer encloses, over a wide parameter box as over a point; and "between directions equal to the bit the term is exactly zero" holds where the direction is an interval.
10. The records that flow are what the body says (Ev's condition on PR 7141), and no reader of a `Carrier` got a view that it should not have.
11. The two filed items say what is true, and give the failure so that somebody could reproduce it.
12. The new rows go red if what they guard degrades: plant faults of your own.

RUN what only a reviewer would: documents through the public doors, oracles of your own, planted faults, and what the body says was not run where you expect it to find something (the slow rows of `editor-core` that measure or check at rest; the demos that measure). Five gates are red on main as well and are not this PR's. Write useful probes as ordinary tests on a branch `lever/measure-arm-review` pushed from the head, and say which you would keep. Do not push to `lever/measure-arm`.

YOUR REPORT, at most 120 lines:
- a verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- findings as MAJOR, MINOR or NOTE, each with `file` and symbol, a failure in concrete terms (the numbers that reproduce it), and DEMONSTRATED (say by what) or BY-INSPECTION;
- each claim above: broken, held (by what you ran), or not tested;
- deviations, those the body reports and those it does not;
- a rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty;
- `## Style`, by the style lane's rules, naming the questions you exercised.

Do not name your own model anywhere, and put no Co-Authored-By trailer in your commits; this overrides the harness's convention. Do not comment on the PR.

Send the report to me as a message with the Claude Code Remote send_message tool, to `session_013mPGJ4iXTxu9AXZwvaWFXJ` (the session that created yours). Then end your turn; do not poll.
