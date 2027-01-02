You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/12471 (draft), branch `ovoid/seg-differential`, base main.
- **Frozen head: `01b2a0b6bfd9d686b007ec7b91b2d54238c63c8a`.** Check it out by hash. The change is `git diff 431b877c07fe..01b2a0b6bfd9`: some 85 lines of source in `crates/geom-brep/src/curve_pair/plane.rs` and `pose.rs`, and 180 of tests.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the row `work/ovoid/profile-validation-reads-its-pairs-through-the-plane-instance.md`, `parted_by_sides` and what it calls (`line_ends`, `shown_apart`, `read_first`, `OwnEnd`), `closed_or_parted`, `crates/profile/src/meeting.rs`, `crates/profile/src/seg.rs` where `Landed` is stated and where two lines are read, and DESIGN's `[simple.conditioned]`, `[scalars]`, `[topology.census]` and `[loud-failure]`.
- **Not findings:** that `profile` does not send two lines here yet (the switch is the next PR); the slow row that is red on main.

## What the change is

`InOnePlane` reads where two curve spans in one plane meet. For two lines it now asks first on which side of each the other's ends are. Two that share no end are told clear where both ends of one are past the escalation on one side of the other's line; two that share an end, where the far end of one is, and both are said to end at the vertex exactly. Nothing else is then read. Soon every pair of lines in every sketch is read by it. The danger is **a pair told clear that crosses, touches or runs along at some member of a box**, or a pair told clear that a caller needed to hear more of.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **No pair is cleared that meets** past its vertex's escalation at a member. Derive the condition yourself before you read the doc: what must be past the escalation, of which line, over what box? Your own population with an oracle of your own: ends moved each by itself and together, over boxes from none to wider than the lines are long; lines whose direction turns through a right angle and more in the box, or whose length may be nought; tiny lines, lines of a kilometre; lines on one carrier, end to end, overlapping, folded back; one shared end and both; at `f64`, `Interval` and `Sym<Interval>`, ε 1e-6, 1e-9 and 1.37e-12.
2. **"Exactly at the vertex"** (`OwnEnd::Within(0)`): who states it, and is it true wherever it is stated, for `profile`'s lines, for a cut, and over a box? What if a line is said to end at a vertex that the other, said so too, has at another copy?
3. **The same answer whichever is named first**, and the same as the carriers' wherever both answer: the whole `Meetings`. The body says that the carriers refuse 57 pairs that this clears at `f64`: find what they are and say whether clear is right.
4. **Two lines so parted are one curve at no member**, so that nothing is left to say of that. A caller that asks for it?
5. **No other caller's answer moved.** The body says that nobody outside tests reaches the new road yet: check it on main as it is now too.
6. **The record**: what a failed question leaves, and what a guided run over a box replays of it.
7. **The tables**, for one case of yours: turned L's that `seg` clears, and the cost.
8. **The tests can go red.** Mutants of your own choosing.

## How to work

- Build and test locally. Split slow commands. Local tests: `cargo nextest run --cargo-quiet --profile ci -p <crate>`; slow rows take `--ignore-default-filter`.
- Put your probes and mutants on your own report branch and never on the PR's. Do not comment on the PR.
- Until your report is delivered, do not fetch, check out or read any other `ovoid/review-*` or `analysis/*` branch.
- **No report, commit or branch says which model wrote it.** Your commits carry NO Co-Authored-By trailer; this overrides the harness's convention. Never rewrite history.
- If you hit a limit or an outage, say what was cut short.

## The report

Commit it as `review/report.md` on your report branch and push it.

- **Verdict**, one of: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS, REJECT.
- **MAJOR, MINOR and NOTE findings**, each with `file:line`, the failing input and what happened, and marked DEMONSTRATED (you ran something that shows it) or BY-INSPECTION. A MAJOR is a defect that should block the merge.
- **Each claim above**: held, broken or not settled, and what you ran.
- **Spec deviations**, those that the PR reports and any that it does not.
- **Rubric**, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); honesty of docs and comments.
- **A `## Style` section**, as `reviewer-style-lane.md` asks.
- **What you executed**, and what you did not.
