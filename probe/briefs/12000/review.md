You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 12000, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review of a small change: claims to falsify, and the style lane beside them. You are its only reviewer. About two hours; read first.

**The setting.** A build over a box certifies only where its record is the one that every member makes. `path_ring_side` reads which side of a cut a ring lies on, by one path after another, and a box may decide by a later path than its members do. This PR keeps the paths off the record and records the side alone. **What a record no longer holds can no longer show that a member parted from its box. If the box can say a side that some member does not share, and nothing is left open, that is a false certificate, and it is the fault to look for.**

## Read first, in full

- `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding, the second half of this review: name the questions that you exercised, and put `sure`, `likely` or `unsure` on every finding); `docs/prompts/implementer-discipline.md`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/12000`, `.../issues/12000/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12. `crates/geom-core/src/k_stats.rs`: `read_in_turn_with`, `ask_in_turn`, `Answer`, `AttemptEnd`.
- `crates/topo/src/chord_join.rs`: `path_ring_side`, `paths_from` and `paths_rung` with their docs, `rehome_rings`, `curved_ring_side`, and what runs before each of the two. `crates/topo/src/ring_path.rs`, module doc.
- The tracker rows of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The division before it holds the premise, for EVERY caller.** The side is one answer for the whole ring only if the ring does not meet the run. The author says that the division reads the ring's vertices and edges against the cut first, and leaves a reading open where they meet at some members alone. List every way into `path_ring_side` (the split, the boolean's join, a blend, a turn, the pieces after a second cut) and say for each what holds the premise. Then look for a body and a box in which the ring reaches or crosses the run at some members, and the box builds with nothing open. A ring that touches the run at a point or along an arc, one that reaches it at an edge's middle and not at a vertex, one of a single closed edge, one reached only at the box's corner.
2. **A box's answer is each member's.** Drive boxes of your own through a split and a boolean of a cylinder's, a cone's, a sphere's, a torus's and a spline's wall with one to three rings, and compare with the members at the ends, the middle and at random: whole records, faces, volume. All four answers: inside, outside, unsaid, tied.
3. **Unsaid and tied.** Where the box says "no side" or "tied", is there a member that says a side? Is something open there each time?
4. **A refusal keeps what it did.** Before, a path's escalation stood on the record by itself. Compare the refusals of main and head, their words and what the leaf's record holds, for a ring that every path leaves in band and for a degenerate path (`PathRefusal::Frame`, now `AttemptEnd::Unsettled`). A leaf that main bisects and the head refuses for good, or the reverse, is a finding.
5. **The callers go on from the side alone.** The author read this off. Is there a reader that takes the paths' verdicts from the record: a pin, a receipt, a K report, the names?
6. **Nothing moves at `f64`** but records' lengths: a draw of your own, not the author's.
7. **The rows can fail**: three faults of your own. The author says that one fault, an undecided path dropped where no side is said, is red in no row of topo's. Find a scene that reaches it, or argue that none does.

**Weigh in the style lane:** Q1 (is there a fifth place that answers which side of a run something lies on), Q5 (the doc of `path_ring_side`, long before and longer now), Q7 (the boxed pair of a refusal and its ending, and whether the door has a plainer way).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts. Prefer the foreground. Never end a turn with a run pending. Other agents share the machine.
- What is enough: a small crate of your own outside the workspace that uses topo's and sweep's public API and `test_support` (a probe crate to start from: `boxfinish/probe-11920-chains` at 23bddc50d96cddaf16deaafebd855ae6a090fe9b, `probe/rv-lab2/`), and topo's unit tests for the readers, by name. topo's test binary takes 8 to 13 GB in rustc: one job, `CARGO_PROFILE_TEST_DEBUG=0`. Don't build sweep's `all` test binary, and don't run whole suites: they are hosted.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push nothing. Keep rows and probes worth keeping as commits in your worktree, and name them in the report. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub. A MAJOR goes to your dispatcher at once, before the report.

## Report

Your final message, at most 100 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.
