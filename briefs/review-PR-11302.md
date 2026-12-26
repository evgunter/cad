(LEVER orchestrator) You are the one REVIEWER of PR 11302 in evgunter/cad: a FULL review, claims to falsify and then the style lane. Frozen head `72b2e141727` (check that your checkout is there). The PR's own change is `git diff origin/oneround/ev-definite-sign...72b2e141727` (4 files, mostly `crates/editor-core/src/coincide/replay.rs`). Work in your own checkout and target directory.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: it is the second half of your report); sections 2 and 8 of `docs/prompts/implementer-discipline.md`; the PR's body and comments; the module docs of `coincide.rs`, `coincide/replay.rs` and `coincide/edit.rs`; DESIGN `[coincidence]` and `[assertions.quiet]`; `topo::boolean::seated_carriers_over_ball` and what it calls.

CLAIMS TO FALSIFY. Each is what I believe, and none is a fact until you have tried to break it.
1. **The ball proves the row.** Where the ball's margin is zero in the symbols, the two carriers are one surface for every value of the variables, and so over both faces, for every kind that a ball answers for (plane, sphere, cone, torus, and any other). Try to build a pair whose ball margin is an identity while the carriers differ: a sense or a side, a cone's other nappe, a spindle torus, a radius that the margin sums away, a maximum or an absolute value that hides a term, a ball whose reach is itself zero.
2. **The faces can prove nothing more.** No pair exists whose margin over the faces is an identity while its ball's is not, or outgrows the budget. The reason given is that the faces' margin is made of the same data. Look at what each expression really sums, at the term budget (`deferred`, 512), and at pairs whose ball is the bigger expression.
3. The two margins are asked of one relation, and the test that the ball "decides the same relation" is right where one of the two is in band.
4. No row's answer moves: rung, reason, advice, component, the variables to join. The author compared 4,881 reads at 1e-9 and 3,392 at two other ε over the tests. Read other documents: the demos, families, a row re-asked after an edit, a cancelled run, and documents of your own with cones, tori and spheres.
5. Keeping the faces' reason for a row at rest, and not for an operation's row, is right. Which readers does each row's reason have? Is the split honest in the text, or should both kinds of row do one thing? Is "a user reads that row's reason" true of the one and not of the other, in the viewer and in Python as well?
6. "Nobody reads which margin proved a row": check `settle`, the zeros a proof rests on, a re-asked proof's drift key, records and goldens.
7. `one_cylinder` and the rest of the cylinder's path are unchanged in every answer.
8. The time: run the three rows named in the body, one at a time, on this head and on `30853b79e32`. Is there an ordinary document that became slower, for asking both margins of every row at rest that fails?
9. The pin goes red if the order is put back, or if the faces are asked after a failed ball. Is a counter in test builds a hook that the code would not otherwise have (DESIGN `[simple.checks]`), and is there a plainer way to hold this?
10. The 14 slow rows are as red on the base, for the same reasons.

RUN what only a reviewer would: symbolic pairs of your own, documents through the public doors, planted faults. The least ε admitted is 1.37e-12: at 1e-12 `cargo nextest` stops and `cargo test` silently falls back to 1e-9. Write useful probes as ordinary tests on the branch `lever/ball-proves-the-row-review`, and say which you would keep. Do not push to `lever/ball-proves-the-row`.

YOUR REPORT, at most 100 lines:
- a verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- findings as MAJOR, MINOR or NOTE, each with `file` and symbol, a failure in concrete terms (what reproduces it), and DEMONSTRATED (say by what) or BY-INSPECTION;
- each claim above: broken, held (by what you ran), or not tested;
- deviations, those the body reports and those it does not;
- a rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty;
- `## Style`, by the style lane's rules, naming the questions you exercised.

Do not name your own model anywhere, and put no Co-Authored-By trailer in your commits; this overrides the harness's convention. Do not comment on the PR.

Send the report to me as a message with the Claude Code Remote send_message tool, to `session_013mPGJ4iXTxu9AXZwvaWFXJ` (the session that created yours). Then end your turn; do not poll.
