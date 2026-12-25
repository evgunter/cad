(LEVER orchestrator) You are the one REVIEWER of PR 11210 in evgunter/cad: a FULL review, claims to falsify and then the style lane. Frozen head `87f38679f8b4f18c7cab7d07e05afb7d77556de7` (check that your checkout is there). The PR's own change is `git diff origin/main...87f38679f8b` (5 files, mostly `crates/editor-core/src/trace.rs`). Work in your own checkout and target directory.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: it is the second half of your report); sections 2 and 8 of `docs/prompts/implementer-discipline.md`; the PR's body and comments; `crates/geom-core/README.md` on levers, claims, float rounding, the run's rounding reach and its admission rule; the doc of `RigidMotion::least_turn` and `Tol::rounding_reach`.

CLAIMS TO FALSIFY. Each is what I believe, and none is a fact until you have tried to break it.
1. `Unreached` is said only where it is shown: no leg whose corner lies in the box, on any frame or placement that a document can give, is told that it never reaches. Attack the diagonal, a pen near a corner of the box, a frame far out and turned, a heading at 45 degrees, both signs, and a leg that is met just behind the pen.
2. Every leg that builds ends where the same corner typed as a point does, to well under ε, at `f64`, and its enclosure holds that corner at `Interval`, at ε 1e-9, 1e-6 and 1.37e-12.
3. The question of `Shallow` is the right one. The bound is `max(|to|, |from|, len) / rate` against the run's rounding reach: derive for yourself how far the end moves for one rounding of the heading, of the coordinate and of a computed pen, and say whether any of them is missed. Does `Tol::rounding_reach` with `Band::enclosure_sign` say this here as it does in `least_turn`, and does nothing at `f64` hold, combine or decide a rounding bound (PR 8299)?
4. The legs that build on main and are refused now are ones that a person is not likely to draw at the default ε. Look for a counterexample: a site plan, a drainage fall, a shallow taper on a long shaft, a profile drawn at large map coordinates. This is the claim that I want broken if it can be, because a class of newly refused drawings that someone would naturally make goes to Ev.
5. Each refusal is true and says what the user can do, at every door: the four faults, their Python tags, `OnCoordinate` where it was `Unreached`, and in band at both ends. Does any caller, test, demo, doc or GUI text depend on the old tag?
6. In band is refused as undecided and never as a definite answer, and the order in which the four questions are asked never gives a false reason where two apply.
7. The changed row (a heading leaning 5.5ε toward a line 1 m off) was right to change, and nothing lost its only row.
8. No other step decides by a rate levered at its own gap: the body's sweep looked for `Margin::levered` in `trace.rs` alone. Look for the class in other shapes and in the neighbouring crates (`profile`'s path verbs, `SelfRef` reads, pncad's sugar), and say where else it stands.
9. The new rows go red if what they guard degrades: plant faults of your own.
10. The body's other statements, as far as they can be checked. Do not rerun what it says was run.

RUN what only a reviewer would: programs through the public doors, oracles of your own, planted faults, and what the body says was not run where you expect it to find something (the rest of `editor-core`'s suite, its slow rows around traced profiles, the demos that draw with `line_to`). Write useful probes as ordinary tests on a branch `lever/trace-reach-review` pushed from the head, and say which you would keep. Do not push to `lever/plane-misses`.

YOUR REPORT, at most 120 lines:
- a verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- findings as MAJOR, MINOR or NOTE, each with `file` and symbol, a failure in concrete terms (the numbers that reproduce it), and DEMONSTRATED (say by what) or BY-INSPECTION;
- each claim above: broken, held (by what you ran), or not tested;
- deviations, those the body reports and those it does not;
- a rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty;
- `## Style`, by the style lane's rules, naming the questions you exercised.

Do not name your own model anywhere, and put no Co-Authored-By trailer in your commits; this overrides the harness's convention. Do not comment on the PR.

Send the report to me as a message with the Claude Code Remote send_message tool, to `session_013mPGJ4iXTxu9AXZwvaWFXJ` (the session that created yours). Then end your turn; do not poll.
