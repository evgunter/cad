You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11199, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel certifies a document over a box of parameters. It runs once on numbers (a member, `f64`) and once on enclosures (`Sym<Interval>`), and a leaf certifies only where both leave the same record of decisions and the box leaves nothing undecided. An undecided reading that stays on the record makes the drive split the leaf; one marked final (`terminal_sliver`) refuses it with no split. Check 9 of the at-rest gate (`crates/topo/src/validate.rs`) asks whether two loops of a face meet, by several arms (corner to corner, corner on an edge, a circle against a line, two straight edges, …), and on main each arm's readings go on the record. This PR asks it as one question at the door, and the record holds the answer alone.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- In `crates/topo/src/validate.rs`: `ring_outer_contact` and all that it calls (`strokes_contact`, `vertex_on_edge_interior`, `edge_trim`, `ring_outer_meeting`, `segments_contact`, `segments_meet`, `lines_meet`, `gaps_apart`, `RingOuterVerdict::of_pairs`), `loop_own_contact`, and check 9's own loop round them (`RING_PAIRS`). Then every caller of the two doors: `shell.rs`, `draft.rs`, `splitting/section_loops.rs`.
- `ask`, `Wanting`, `Answered` and `AttemptEnd` in `crates/geom-core/src/k_stats.rs`; `docs/ERROR-DESIGN.md`, E6 and E12.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11199 --jq .body`, `gh api repos/evgunter/cad/issues/11199/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **A box that reads two loops apart has every member read them apart, whatever was read past.** Take the four bullets of `whether_loops_meet`'s doc one by one, each against the code of its arm. Where does an arm pass an UNDECIDED reading and go on, and is what answers after it true at every member? Look at: an arc whose trim is read by a point or a chord; a whole circle and a tangent line; two circles that nearly touch; an edge shorter than ten times the band; a corner in band of two edges at once; a kind of edge that the search never draws (arcs that are not whole circles, a slot's round end, an ellipse, two edges of ONE loop through `loop_own_contact`).
2. **A box that reads a meeting has no member read them apart.** A pair that meets stops the search, with other pairs left undecided. Is each kind of `RingContact` definite over the box?
3. **The record of a member that answers as the box does is the box's.** The new search compares records only where the pair is apart. Compare them where it meets too, and through the callers: does anything else that a caller does after the answer (check 9's `RING_PAIRS`, the shell's, the split's and the draft's own readings) turn on the SHAPE of the contact, on which loop is asked first, or on an arm?
4. **`ClearAsRead` is told by the edges' kinds alone**, so a box and its members agree on it. Does `arms_read_every_pair` say "all read" for a pair that an arm skips silently? A false `Clear` on the record is a MAJOR; so is a caller that took "apart" on main from something this now hides.
5. **A refusal is final only where everything undecided is.** Can a leaf be refused as final where a smaller box answers? Can one be left to split for ever where the answer is a refusal at every member?
6. **No verdict that a caller gets has changed, at `f64` and over a box.** Compare main's door with this one on drawn loops, verdict by verdict, with arcs and slots among them.
7. **The rows can fail**: two or three mutants that the body does not list. The author says that the search sees none of the single faults, and that each has one written pose. Is there a single fault that neither sees?

**Weigh in the style lane:** Q1 (is this question asked elsewhere: `loop_crossing`, the profile's `segments_meet`, `outlines_disjoint`?), Q2 (the doc of `whether_loops_meet` carries an argument that nothing enforces: which part of it could a type or a check carry?), Q3, Q7 (`met` handed out of the closure beside the answer; `ClearAsRead` as `Zero`).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one randomized hunt at the door that draws what the author's does not (arcs, slots, short edges, two edges of one loop), box against members and head against main; written poses for the bullets you doubt; the mutants. Don't run whole suites. topo's unit-test binary can take most of a small machine's memory: build it alone.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/loops-meet` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
