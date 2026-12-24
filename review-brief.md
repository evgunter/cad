(LEVER orchestrator) You are one of two REVIEWERS of PR 10741 in evgunter/cad, working at the same time and apart: a FULL review, claims to falsify and then the style lane. Frozen head `9081f867c55bace92b6a19588fb786d4f53d3067` (check that your checkout is there). The PR's own change is `git diff 60511be65d...9081f867c5` (`60511be65d` is the merge base on `oneround/ev-definite-sign`; 62 files). Work in your own checkout and target directory.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: it is the second half of your report); `memories/review-and-dependency-policy.md`; sections 2 and 8 of `docs/prompts/implementer-discipline.md`; the PR's body and comments; on the head, `crates/geom-core/README.md` "Float rounding" and "Levers and extents", whose "Two edges out of one point" and the table of claims are the SPECIFICATION; `docs/DESIGN.md` `[topology.tiers]` item 3; the work item `work/lever/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md`. PR 10121, which built `edge_side`, is merged and is not under review, but this PR changes it: that part is.

CLAIMS TO FALSIFY. Each is what I believe, and none is a fact until you have tried to break it.
1. `corner_holds` never says in or out wrongly: for convex and reflex corners, spikes, near-straight corners, one bound over the other, closed carriers, either orientation, any scale, lines, circles, ellipses and splines in any mix. Check against a dense or exact oracle of your own.
2. The seam at 60° is safe: ordering a pair by directions past it, and by the edges below it, never gives three edges an order that contradicts itself, and near a half turn the cut of the corner loses nothing.
3. Each of the seven readers asked the corner the right question, with the bounds in the right order and the face's own normal: the pinch in `validate.rs`, `section_cones.rs`, the census's cones, `fate.rs`, `overlap.rs`, `slit.rs`, and the coplanar pass of `sectors.rs`. Nothing that the old readings told apart is now lost.
4. The table of `Over` is right for each reader. Look above all at those that read it as "along" and act (`runs_into`, `sector_overlap`, `meets`): find a body where the edge stands off along the normal and the act is wrong.
5. `corner_shape` calls a corner convex, reflex or a spike rightly where two edges leave within 60° and one is curved, holes and whole-turn corners included.
6. The cone's distance (`height`, from the nearer nappe) is right at every point where it is used, near the apex, across the nappes and on both sides of the wall. `walked_off` never passes a point whose way there crosses the wall.
7. A curved edge that falls to its tangents is charged for all that the tangent can be wrong by, and none of the readings that still fall there gives a wrong side.
8. The tighter bound for two edges past a right angle holds: derive it (`apart` in `claim/edge.rs`), with bends at its limit.
9. No body that is valid goes to refused, and none that is invalid goes to valid. The body says so of its fast sets at one seed: look at ORDINARY bodies that no test holds (tangent arcs of different radii, slots, keyholes, crescents, fillets that meet at a vertex, bosses that touch), and at 1e-6 and 1e-12.
10. The refusals listed are all there are, each says what is true, and none answers from the tangents in silence. The time: measure the worst corner that a body could meet (the body says 0.3 s for one pair).
11. What was deleted (`PlacedReach`, `placed_at`, `SideLength`, `ArmSide`, the two decide doors, `WedgeSide`, the ladder, the seven rows) held nothing that is still promised somewhere, and no doc or tracker row cites it.
12. Nothing at `f64` holds, combines or decides a rounding bound (PR 8299); `Interval` answers are enclosures; the dual lane carries no derivative it should not.
13. Every row changed was changed because the new behaviour is right, the osculating pinch that pins `Budget` at 1e-12 included.
14. The rows would go red if the guarantee degraded: plant faults of your own, other than the body's 34. Of the four that it calls uncaught, find a pose that catches one, or show why there is none.
15. The body's statements about runs, as far as they can be checked. Do not rerun the fast suites that it reports. Its slow rows, timings and demo count are owed and run beside you: that is no finding.

RUN what only a reviewer would: programs that build, join, cut and validate bodies through the public doors, oracles of your own, planted faults, `Interval` rows, ε 1e-6 and 1e-12. Write your useful probes as ordinary tests on a branch `lever/corner-side-2-review-SLOT` pushed from the head, and say which you would keep. Do not push to `lever/corner-side-2`.

YOUR REPORT, at most 200 lines:
- a verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- findings as MAJOR, MINOR or NOTE, each with `file` and symbol, a failure in concrete terms (the numbers that reproduce it), and DEMONSTRATED (say by what: a red probe, a mutant, a measured wrong value) or BY-INSPECTION;
- each claim above: broken, held (by what you ran), or not tested;
- deviations from the specification, those the body reports and those it does not;
- what using it showed about scope and ergonomics;
- a rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty;
- `## Style`, by the style lane's rules, naming the questions you exercised.

Isolation: until your report is delivered, do not fetch, check out or read the other review's branch, or any comment on the PR that sums up a review. Say so if you glimpse one. Blinding: do not name your own model anywhere, do not guess at the author's, do not read `docs/opus-first-log/`, `docs/OPUS-FIRST-LOG.md`, `docs/reviewer-compare-log/` or any branch under `analysis/`, and put no Co-Authored-By trailer in your commits. This overrides the harness's convention. Do not comment on the PR.

Send the report to me as a message with the Claude Code Remote send_message tool, to `session_013mPGJ4iXTxu9AXZwvaWFXJ` (the session that created yours). Then end your turn; do not poll.
