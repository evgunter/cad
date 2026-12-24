(LEVER orchestrator) You are one of two REVIEWERS of PR 10486 in evgunter/cad, working at the same time and apart: a FULL review, claims to falsify and then the style lane. Frozen head `f704d6d0c1941217b0b26a6940332e53f32690d3` (check that your checkout is there). The PR's own change is `git diff origin/lever/line-hinge-base f704d6d0c1`: that base (`a899e87c35`) is a merge of `oneround/ev-definite-sign` at `f6b5e79ea0` and RESTFRONT's meter (PR 10099) at `1c1cb81292`, whose diff is not under review. Work in your own checkout and target directory.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: it is the second half of your report); `memories/review-and-dependency-policy.md`; sections 2 and 8 of `docs/prompts/implementer-discipline.md`; the PR's body and comments; on the head, `crates/geom-core/README.md` "Float rounding" and "Levers and extents", and `crates/topo/README.md` on tier 3 (the meter): together they are the SPECIFICATION. The rule: two faces part along an edge only as far as the NARROWER one runs across it, and an edge is a corner, smooth or in band by what they part by there. The work item is closed on this branch: read it with `git show a899e87c35:work/lever/a-dihedral-along-a-line-edge-is-levered-from-the-edges-line.md`.

CLAIMS TO FALSIFY. Each is what I believe, and none is a fact until you have tried to break it.
1. An edge is stored under the class that tier 3 reads at rest, by EVERY door that writes one (Euler operators, attach and restate, split, join, kill, the boolean's descriptions, `finish`'s seams, offsets, face replacement, STEP import, the blend's contact). Derive the list of doors yourself, and find one that the body does not name.
2. The run across is a bound from below on the narrower face's run where a definite sign is served, and from above where a Zero is, for every edge kind (line, circle, ellipse, spline), convex and concave faces, holes, faces of several loops, periodic faces and seams, and faces that are narrow at one end only. No wrong corner and no wrong smooth is answered.
3. `SpecEdge` says rightly what each door writes: minted, stored, a piece of a split edge, two merged. Find a door that passes the wrong one, and what it stores then.
4. The three readings left at the plain reach (a minted edge, one face on both sides, a sliver face) cannot store a class that rest reads otherwise.
5. A join, and the split's own edge, are read at the right vertex, closed edges and edges whose both ends are at one vertex included.
6. The slit asks whether a wall parts before it asks to which side, and no slit that was rightly sided before is now called parted from nothing, or the reverse.
7. The parallelism lever `min(R, 1/|κ_rel|)` is right for a declared tangency, and so is `sliver_of`'s. The jet probe's loosened tube, `K·ε·max(1, 1/(κ_rel·R))`, is what the geometry gives and not what the test needed: derive it.
8. The body's account of what refuses, against the base alone and against the base with the meter, is complete. Look for ORDINARY bodies (sizes a user would write) that built on either and refuse here, or that build here and are wrong at rest. The union by order of its operands is known and is the next unit: measure how far it reaches, in sizes, and whether an ordinary body meets it.
9. The panic at `finish.rs` ("settled tangency demands a description") cannot be reached on this head.
10. Nothing at `f64` holds, combines or decides a rounding bound (PR 8299), and the `Interval` lane's answers are enclosures.
11. Every fixture and test changed was changed because the new behaviour is right, and none to turn green: take each one in "Fixtures and rows changed", the four strip poses, and the short-arc rows, and argue it from the geometry.
12. The rows would go red if the guarantee degraded: plant faults of your own, other than the body's twelve.
13. The *Not yet* in `geom-core`'s README and the tracker rows, filed, closed and re-ranked, say what is true.
14. The body's statements about runs, as far as they can be checked: read the status and the commit. Do not rerun the fast suites that it reports. It says itself that 285 slow rows are not covered, and that its reading-by-reading comparison ran on an earlier base.

RUN what only a reviewer would: programs that build and join bodies through the public doors, comparisons of what a door stores with what tier 3 reads, exact or dense oracles of your own, planted faults, `Interval` rows, ε 1e-6 and 1e-12. Write your useful probes as ordinary tests on a branch `lever/line-hinge-review-SLOT` pushed from the head, and say which you would keep. Do not push to `lever/line-hinge`.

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
