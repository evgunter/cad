(LEVER orchestrator) You are the one REVIEWER of PR 11210 in evgunter/cad: a FULL review, claims to falsify and then the style lane. Frozen head `8b5dbbc7d62` (check that your checkout is there). The PR's own change is `git diff $(git merge-base origin/main 8b5dbbc7d62) 8b5dbbc7d62`; fetch enough history for that base to be right. Work in your own checkout and target directory.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: it is the second half of your report); sections 2 and 8 of `docs/prompts/implementer-discipline.md`; the PR's body and comments; `docs/PATHS-DESIGN.md` sections 2 and 3; `crates/geom-core/README.md` on levers, float rounding and "Re-posing, never charging"; `work/lever/a-shallow-drawn-legs-end-is-fixed-only-as-well-as-its-pen.md`. An earlier version of this PR was reviewed and rebuilt: `git show origin/lever/briefs:reviews/PR-11210.md`. Read that review AFTER you have formed your own view of the claims, and say so.

WHAT IT DECIDES. A leg "until x = c" is a step of its own, whose end holds `c` to the bit. It refuses only where a refusal is shown, and what rounding does to the other coordinate of the end is not asked here: that is a known and filed gap, so do not report it again unless the text hides it.

CLAIMS TO FALSIFY. Each is what I believe, and none is a fact until you have tried to break it.
1. The written coordinate is the end's to the bit, at every scalar and through every later reading: the close of the outline, a mirror or a placement of the sketch, a fillet or a chamfer on that corner, a trim, an outline read back from a file or by Python, and the extruded body's vertex. Where something else recomputes it, say where.
2. Each of the three refusals is true, and its words help. No leg that meets its coordinate inside the box is told otherwise, at any pen, heading and sign; in band is never a definite answer; and the order of the questions never gives a false reason.
3. No drawing that built on main and that a person would make is refused now. Look for one: falls, tapers, long shafts, large map coordinates, a leg of zero length that some family's member has.
4. The box's diagonal is the right lever, and is the session's box wherever a program is lowered: in a document, a part placed in another, a library call with no session, Python.
5. Documents saved before read as before. "May move by rounding" is all that changes: no name, selection, digest or key moves otherwise. Write old-form files and read them.
6. The content key and the lane key: two programs that differ in the axis or the number never share a build, and two that do not differ do. The author found that his first row for this could not fail. Check the ones that stand now, and check the claim that three older rows have the same hole.
7. The derivative at `Dual` is right in both coordinates, against differences, with the coordinate, the heading and the pen each a variable.
8. In `the_falls_of_a_site_plan_build` the author changed the earlier reviewer's oracle, since at 1.37e-12 it charged the leg with the rounding of the row's own `y0 + rise`. Is the new oracle independent of what it tests, and would it still catch an end that is off?
9. The viewer's editing of these legs ("until x", "until y"): switching a leg to this kind and back, an expression in the field, an undo, a value that refuses. Nothing is lost or rewritten.
10. The one-word change to `flagged_census` is right and hides nothing.
11. The rows go red where what they guard degrades: plant faults of your own.

RUN what only a reviewer would: programs through the public doors, oracles of your own, planted faults, and what the body says was not run where you expect it to find something (the slow set around profiles; the viewer's rows need `RUST_MIN_STACK=8388608` for some). The least ε admitted is 1.37e-12: at 1e-12 `cargo nextest` stops and `cargo test` silently falls back to 1e-9. Write useful probes as ordinary tests on the branch `lever/plane-misses-review-2`, and say which you would keep. Do not push to `lever/plane-misses`.

YOUR REPORT, at most 100 lines:
- a verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- findings as MAJOR, MINOR or NOTE, each with `file` and symbol, a failure in concrete terms (what reproduces it), and DEMONSTRATED (say by what) or BY-INSPECTION;
- each claim above: broken, held (by what you ran), or not tested;
- deviations, those the body reports and those it does not;
- a rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty;
- `## Style`, by the style lane's rules, naming the questions you exercised.

Do not name your own model anywhere, and put no Co-Authored-By trailer in your commits; this overrides the harness's convention. Do not comment on the PR.

Send the report to me as a message with the Claude Code Remote send_message tool, to `session_013mPGJ4iXTxu9AXZwvaWFXJ` (the session that created yours). Then end your turn; do not poll.
