(LEVER orchestrator) You are the one REVIEWER of PR 11062 in evgunter/cad: a FULL review, claims to falsify and then the style lane. Frozen head `dd41faff0bbeffed5c239bb5bc3de03130b94bcc` (check that your checkout is there). The PR's own change is `git diff 35ae273702b...dd41faff0bb` (14 files). Work in your own checkout and target directory.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: it is the second half of your report); sections 2 and 8 of `docs/prompts/implementer-discipline.md`; the PR's body and comments; on the head, `crates/geom-core/README.md` on claims and on float rounding, and what `crates/editor-core` and `crates/topo` say of the coincidence replay and of what makes a row *proven*.

CLAIMS TO FALSIFY. Each is what I believe, and none is a fact until you have tried to break it.
1. `claim::met` asks its question the same way at every scalar (`f64`, `Interval`, the duals), so two lanes of one recipe keep the same record up to it. Look for a pair of bounds where the *next* question differs between lanes; the doc admits one case (two wide bounds that touch at one end). Can an ordinary body meet that case, and does it then refuse at a box where the old code answered?
2. `met`'s answer is always a true bound on the range: the common part where the ends are in order, the hull at a Zero miss. Nothing narrower than both bounds is acted on as if it were certain. The margin's clip at zero hides no wrong bound, and carries no derivative at a dual that it should not.
3. A miss in the band refuses as undecided (`InBand`) and one past it as `Disjoint`; the text a user sees for each is true, and every reader of `AllRefused` treats the two rightly.
4. The replay's second reading (`seated_carriers_over_ball`, for every pair but cylinders) calls a pair proven only where the symbols prove one carrier. Try to make it prove a pair that is not one: cones of one apex and axis with other angles, or opposite nappes; tori of one centre and axis with the radii swapped or a sense turned; spheres of one centre with radii that agree in number and not in symbols; planes; carriers of two kinds; a pair whose orientation is opposite. And the other way: pairs that main proves and this still calls unproven, cylinders included.
5. The needle cavity's exception was right to go: the channel at 12ε, in every pose of the row, builds the right body. The closed `work/germ` item says what is true, and nothing left of that defect is lost with it.
6. The washer's pin moved for the reason given (four `PlaneEqRead::Parallel` out, six `CarrierPairRead::SomePoint` in), and no question is asked twice.
7. `pncad-py` builds with its `python` feature, and the two values the Python side shows are what they were before PR 10807.
8. The new rows go red if what they guard degrades: plant faults of your own.
9. The two new tracker items say what is true, with a priority that fits.
10. The body's statements, as far as they can be checked. Do not rerun the fast suites. The rows that it lists as still red are known and are no finding.

RUN what only a reviewer would: programs through the public doors, oracles of your own, planted faults, and ε 1e-6 and 1e-12, which the body says were not run: at least the changed and new rows and their modules. Write useful probes as ordinary tests on a branch `lever/two-lanes-one-door-review` pushed from the head, and say which you would keep. Do not push to `lever/two-lanes-one-door`.

YOUR REPORT, at most 120 lines:
- a verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- findings as MAJOR, MINOR or NOTE, each with `file` and symbol, a failure in concrete terms (the numbers that reproduce it), and DEMONSTRATED (say by what) or BY-INSPECTION;
- each claim above: broken, held (by what you ran), or not tested;
- deviations, those the body reports and those it does not;
- a rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty;
- `## Style`, by the style lane's rules, naming the questions you exercised.

Do not name your own model anywhere, and put no Co-Authored-By trailer in your commits; this overrides the harness's convention. Do not comment on the PR.

Send the report to me as a message with the Claude Code Remote send_message tool, to `session_013mPGJ4iXTxu9AXZwvaWFXJ` (the session that created yours). Then end your turn; do not poll.
