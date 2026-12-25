You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11024, at the FROZEN HEAD that your prompt names, against its merge base with main (`git merge-base origin/main <head>`).

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel certifies a document over a box of parameters: it runs once on numbers (the nominal, `f64`) and once on enclosures (the box), and a leaf of the box certifies only where both runs leave the same record of decisions and the box leaves nothing undecided. Validation of a sketch reads every pair of segments for a contact, and starts with cheap screens (do their projections lie apart?). A screen's sign turns where two walls draw level, though nothing meets, and its undecided reading stayed on the record after the pair was answered. So an L with a movable inner wall certified nowhere. The PR makes a pair ONE question (`Gate::SegmentsMeet`) through the reader door `k_stats::ask`, whose record is the answer, and makes the screens one-sided tests that leave nothing. Beside it, the arc arms now ask their proofs of clearance before they ask how the carriers meet, which changes `f64`.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `ask`, `read_in_turn_with`, `one_sided`, `OneSided`, `Wanting`, `Answer`, `Says` in `crates/geom-core/src/k_stats.rs`, and ERROR-DESIGN's E6.
- `crates/profile/src/seg.rs`: `pair_contacts` and all that it calls (`gaps_apart`, `line_line`, `line_sides`, `collinear_overlap`, `line_arc`, `arc_arc`, the three `…_clear_of_…` certificates, `candidates`, `touches_from`, `arc_span`), and `judge_pair` with its callers in `validate.rs`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11024 --jq .body`, `gh api repos/evgunter/cad/issues/11024/comments`), and the two rows that it closes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **A box that answers a pair with nothing left open answers for every member**: each member that builds gives the same answer and the same record, and NO member refuses. The body names four ways that a pair answers with nothing on the record. Take each apart, over boxes that members share only in part. One that I could not settle by reading: `line_sides` reads the overlap along one segment where the box has its two sides on the line and the other's undecided, and a member may take the overlap along the OTHER segment, whose length differs by the cosine between them. Can the box then decide what that member leaves in the band?
2. **What a pair answers past and is not shown to be harmless stays open** (`candidates`, the chord read both ways, `touches_from`, `touches_only_near_the_shared_end`), and nothing else is dropped. Look also at definite readings: `ask` drops the attempt's VERDICTS, so a member that took another road through definite readings now leaves the same record. Is the answer (`Meeting`) all that anyone goes on from?
3. **The search can see what it claims to.** `pair_question_fuzz` compares nine members spread evenly over the box, with one parameter. Which poses does it never draw: adjacent pairs with two shared ends, near-full arcs, concentric arcs, segments a few bands long, pairs whose contact turns between two of the nine? Draw those.
4. **The `f64` change only takes away refusals of pairs that are clear.** The three certificates used to run only where the carriers' clearance was in the band; now they run always. `segment_clear_of_circle` and `arc_clear_of_circle` charge their rounding. `arc_clear_of_carrier` charges none, and its proof at `f64` used to rest on the clearance being in the band. The new text argues that a wrong miss would have to outrun a depth of about `√(2rKε)`, "compressed near a full turn". Check that argument, and hunt a counterexample: large radii and coordinates, near-full arcs, the least ε (1.37e-12, K = 10), a line that cuts a small cap off. A crossing pair read as clear is a MAJOR.
5. **A refusal says what it did.** The gate in the message, the site, whether it is called final (`Wanting::rests` in `Screen::before` and `line_sides`), and that a leaf which a split could settle is split.
6. **The moved pins are right, and not only re-blessed**: the planted flip's mass (0.51 to 1/12) and `containment`, `docm9_range`'s replaced row, `m4_pr6_eps_diff`'s lost shift, `revalue_corpus`'s ten `SegmentsMeet` partings.
7. **The price.** Every line and arc pair, and every pair of arcs, now runs its certificates at `f64`. Time the validation of a sketch with a few hundred arcs (a gear, a plate of holes) against the merge base.
8. **The rows go red** for what their docs say.

**Weigh in the style lane:** Q1 (`Screen` beside `Wanting`, `OneSided` and `answered_past`-like tools that exist already; `topo`'s `gaps_apart`), Q2 (the long proofs in doc comments: does each state what holds?), Q4 (who else relied on the certificates being asked only on an `Err`), Q5 (the README's new bullet, the module table of gates).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; the PR's own search run once with your changes to its draws, for claims 1 to 3; a hunt at `f64` for claim 4; the timing of claim 7; a driven sketch or two for claims 5 and 6 where the reading leaves a doubt; the mutants that you find worth it. Don't run whole suites: the author runs them on this head.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/pair-question` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
