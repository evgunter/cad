You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11705, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The validity census of a body made of several solids ends with a backstop: for each pair of solids, could one lie inside the other? A gate compares the corners of one with the box of the other, and where the gate does not part them a probe places every corner against the other's material. The pair's name went on the decision record wherever the gate did not part it. A name that a leaf has and the nominal has not (or the reverse) makes the drive refuse the leaf. So a part whose end slides through flush with its neighbour's certified nothing. Here the search asks whether the two solids are SHOWN APART, by the gate or by the probe (`Probe::AllOut` both ways, every shell with a corner, nothing found or left open of the pair), and such a pair leaves neither its name nor its readings. What the change risks is a certificate: a pair that some member of a box does not have apart, and which now leaves no trace.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/ERROR-DESIGN.md`, E6 and E12.
- `docs/DESIGN.md`: the clause `[verdicts.apart]`.
- `crates/topo/src/census.rs`: `backstop_instance_containment` whole, with `probe_vertices`, `meets_found`, `sweep_cross_solid_backstop` and its first arm (`backstop_face_proximity`), and what `stands_on` (PR 11219) lets pass; `crates/topo/src/solid_contain.rs`: how a point is placed `In`, `Out`, `OnBoundary` or refused over a box.
- `crates/geom-core/src/k_stats.rs`: `read_candidate`, `screen_candidate`, `step`, `CandidateRead`; `crates/editor-core/src/drive.rs`: `classify_replay` and how records are compared.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11705 --jq .body`, `gh api repos/evgunter/cad/issues/11705/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **"So it is at every member."** The argument is: the sweeps and the first arm left no meeting of the two boundaries open, so the boundaries do not meet, so each shell is wholly in or wholly out, and one corner says which. Attack each step. Is there a pair of solids whose boundaries meet, or may meet at some member of a box, and of which nothing is found or left open: a pair of faces that a sweep passes without a word, one read `Clear` on a reading that holds at a point only, one that `stands_on` lets pass, one whose finding names other solids than these two or none, a face on a spline or a torus, faces with no edge? If one exists, does main's name catch it, and does this head lose it?
2. **The order of the readings.** `on_record` is read off the findings that stand BEFORE this arm, and `errors.len() == told` off what this closure pushed. Is there a way for a finding of the pair to be pushed after, or by another pair's turn, or to be dropped where the candidate comes out clear?
3. **`all_out` over a box.** Every corner decided `Out` over the box is `Out` at every member. Is it, for a corner whose place the box knows badly, for a ray that passes near an edge, for a container that is unbounded or whose side at infinity is held (`selections`)? What the probe read goes with the clear answer: can a reading that a member decides the other way be lost so, and can an escalation be lost that the drive should have split on?
4. **`step(SHOWN_APART, …)`**: which logs does it drop, and may each be dropped? Compare what a member leaves with what the box leaves for pairs that are NOT shown apart too (`Stands` against `Unread` against nothing), at widths where the gate, the probe or a wall pair is in band. A record that differs with nothing turned is `Parted`, a kernel defect. Draw it: two solids of drawn shapes, a drawn box, seven members.
5. **`every_shell_seen`**: a shell with a corner that is exempt or passed, a shell whose only corner is shared or not its own, a solid of several lumps where one is a full sphere or torus (no corner), voids within voids.
6. **"Findings do not move."** 928 pairs of topo's fast set; sweep's was not finished. Run drawn unions and glued assemblies on main and here at `f64` and compare findings and results. Any difference is a MAJOR.
7. **What a document gains and what it loses.** The body's table was taken with a trial on an older main. Drive three of its poses here and on main, and two poses that it does not have: a part that comes to TOUCH its neighbour at the end of the slide (it must not certify past it), and one that slides through flush while its wall is within 10 ε of the hole's.
8. **The new example of a turn** (`a_block_slid_off_what_it_rests_on_…`): does it hold what the old row held, or is a protection gone with the old one? Is there still a row that is red where the pair's name is wrongly left out for a pair that is NOT apart?
9. **The rows can fail**: mutants that the body does not list: the empty list read as all out, `on_record` left out, `every_shell_seen` left out, `told` taken after the probe.

**Weigh in the style lane:** Q1 (`Probe::AllOut` beside `Probe::Clear` beside `CandidateRead::Clear`: three words for near things; is one of them the question?), Q2, Q4 (who else relied on the pair's name to stand for "the probe ran"), Q5, Q7 (the closure answers and pushes findings, and counts them with `told`), and the long comment of the arm: is it one argument, said once?

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one harness in `topo` for claims 1 to 6 and one through `editor-core` documents for 7 and 8 (each built once, at main and at the head); the mutants on `solids_apart_rows`. topo's unit-test binary is large: `-j 2`. Don't run whole suites: hosted runs are on their way into the body.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to the branch that your session names (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
