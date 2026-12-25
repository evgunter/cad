You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11155, at the FROZEN HEAD that your prompt names, against its merge base with main (`git merge-base origin/main <head>`).

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel certifies a document over a box of parameters: it runs once on numbers (a member, `f64`) and once on enclosures (the box, `Sym<Interval>`), and a leaf of the box certifies only where both runs leave the same record of decisions and the box leaves nothing undecided. A Boolean asks which side of one solid a piece of the other lies on, by reading points of the piece (its vertices, its edges' middles, a point inside a flat face) until one is off the solid's boundary. This PR makes that one question: the record holds the side, and none of the points read on the way. So where a box and a member read the side at different points, the leaf now certifies. That is right only where every point of the piece off the boundary is on one side, at every member.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/topo/src/stands.rs` (module docs, `cells`, `ladder`, `ladder_agreeing`, `face_interior_point`, `Tally`, `witness_insides`); `crates/topo/src/boolean/shell_witness.rs`; in `crates/topo/src/boolean/join.rs` `resolve_roles_geometric`, `loop_roles`, `sliver_along_a_slit`, and every other caller of `complex_side`.
- `Answer`, `Says`, `ask`, `asked`, `asked_bare`, `AttemptEnd`, `DoorRead` in `crates/geom-core/src/k_stats.rs`; `climb`, `climb_evidence`, `Answering`, `Evidence`, `Ranked` in `crates/geom-core/src/ladder.rs`; ERROR-DESIGN's E6.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11155 --jq .body`, `gh api repos/evgunter/cad/issues/11155/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The premise: no complex that reaches `complex_side` crosses the other solid's boundary, at any member of a box that answers.** The author says that the rows assume it and do not test it, and that once it fails "this record would no longer show two members reading different sides". Before this PR the record was a second guard. For every caller: what has proved, on the record of the same leaf, that the piece does not cross (a shell no edge of which was cut; a section loop's region)? Is there a piece that crosses at a member and was let through (a touch read as none, a pair the prefilter let go, a face that was never asked, a slit)? If you find one, does the certificate then cover a member with another body? That is a MAJOR.
2. **`On` is stated only where each witness was decided to lie on the boundary.** It is also what a complex gets that offers NO witness at all: only curved faces, no vertex, edges without a certified curve; or a flat face no candidate of which certified. What do the callers do with `On` then, was it the same on main, and does the doc say it? Can a box and a member differ in how many witnesses they are offered, and both answer?
3. **What is left open stays open.** `asked_bare` answers and keeps the live escalations of its readings: is that so for each of these, in a box? A witness left undecided ahead of one that reads a side (superseded: right, by the premise); a witness undecided with every other one on the boundary (unanswered, its escalation on the record); a face with an undecided candidate and none that certifies, the others `On` (must not be a clean `On`); a limit met; an abort. Then the refusals: an abort's readings are now one escalation or `Unanswered`: can a leaf that used to split now stop as `Parted` or as a sliver, or a real refusal lose the reading that it quotes?
4. **`PointRead::Alike` is right for both of its readers**, `complex_side` and `witness_insides`, and `Itself` is needed for the other two: `ladder_agreeing` (check 10) and `side_reader::aim_at`. Does `aim_at` build anything from the point, or decide by it?
5. **The callers read the new `Reading` as they read the old one.** `Undecided` with nothing kept became `Side(On)`. In `resolve_roles_geometric` and `loop_roles`: every pair of (outer, ring) out of In, Out, On, Undecided with a limit, Undecided in band, on main and here. The `unreachable!` in `shell_verdict`: can `Ranked::Neither` still arrive, as with a limit AND nothing kept?
6. **`f64` answers do not move.** The author compared 2,920 searches and 5,054 sides. By reading: the order of the candidates, the point that comes back, which refusal comes first, and that `across_edges` is still asked only when it is needed.
7. **The rows can fail**: by two or three mutants of your own that the body does not list. Both rows fix their seed and carry a floor: is each a fixture (shape 3 of the implementer discipline's list) or a search?

**Weigh in the style lane:** Q1 (`shell_witness::Reading` beside `stands::Reading`: two types with one name; is the wrapper needed, or should the ladder say `On` itself?), Q2 (the premise is argued in a doc comment: could the caller hand in what proved it?), Q5, Q7 (`candidates` in `face_interior_point`).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one randomized hunt over `complex_side` alone (claims 1 to 3), built on the PR's own rows; two or three driven bodies for claim 2 where the reading leaves a doubt; the mutants. Don't run whole suites: they are green hosted. sweep's `all` test binary takes over 8 GB in rustc: `CARGO_BUILD_JOBS=2`, or leave it.
- Reds that main has too: say so by name, and go on (`escalation-question-marks` and `reader-door-catches` are red on main).
- Push rows and probes worth keeping to `review/one-side` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
