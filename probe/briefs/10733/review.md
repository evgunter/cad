You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10733, at the FROZEN HEAD `57d810cba32ad69f5545dc216a039f6eea5a3274`, against its merge base with main, `5038de1a29414b04f298e92d53a19d9f93ad9cad`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Two solids may touch along a circle that is an edge of a face of each: a shared rim. Whether the boolean glues a junction there rests on `crates/topo/src/rim_wedge.rs`: the rim is cut at every place where a face's membership may change, each piece between two cuts is read at its midpoint, and the pieces that both faces hold say on which side of the rim each leaves it. A cut that is missed makes one piece of two, and one point then speaks for both. The cuts where a face's OTHER edges cross the rim came from closed forms of this module's own, which lost crossings and did not read an ellipse or a spline. This PR asks `geom_brep::curve_pair::meet`, the reader that every other question about two edges asks, through `census::meet_unlogged_past`.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/topo/src/rim_wedge.rs` whole, first `touch`, `reach_as`, `crossings`, `contains`; `junction_of`, `route_rim` and `nested_rim` in `crates/topo/src/boolean/mod.rs`; `meet_unlogged_past` in `crates/topo/src/census/curved.rs`; `Meetings`, `meet` and `apart_past_ends` in `crates/geom-brep/src/curve_pair*`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10733 --jq .body`, `gh api repos/evgunter/cad/issues/10733/comments`), and `work/boxfinish/a-rims-crossings-with-a-larger-edge-circle-are-lost-where-the-small-rim-leans.md`.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **No cut is lost.** Every place where a face's membership along the rim can change is a cut, for lines, circles, ellipses and splines. `crossings` takes `points` and `beside`, keeps those that are inside the edge, and leaves an end of the edge to `on_rim`. Two readers then decide about one end: can `meet` say "at its end" where `on_rim` says "not on the rim", so that nobody cuts there? Is a touch, which changes no membership, harmless as a cut?
2. **A shared run is dropped rightly.** `crossings` does not look at `Meetings::shared`. An edge that `rides` decides is not the rim (the whole circles are compared) may still be one curve with it over its own short span. I read that both its ends are then cuts, and the stretch between them is read on the face's boundary, so `Departure::EdgeKindUnread`. Is that so for every such pair, at every ε, for a spline that follows the rim over part of itself, and for an arc that nearly does?
3. **Standing apart is no refusal.** Where `meet` refuses and `apart_past_ends` shows the two apart with no shared end, `crossings` answers "none". Is that proof sound for two curves in different planes (the normal is then only a direction to measure across), and for a rim that is a closed span? A false "apart" loses a cut in silence.
4. **No junction is glued that should not be, in either operand order.** The ring and the peg are the PR's case. Build others: faces that run out over the rim along lines, arcs, ellipses and splines, rims from 5 µm to 1 m, leaning by less than the zero over the rim, both orders, at ε 1e-9, 1e-6 and the least (1.37e-12). A different answer by operand order is a finding whichever one is right.
5. **What went from an answer to a refusal is what the body says**: 165 of 7,797 pairs in one plane, none of them a clear miss, and no union that built refuses now. What did the draws not contain? Look for everyday bodies among them: a fillet that runs into a rim, a boss tangent to its plate's edge, a keyway to the edge of a bore.
6. **The conflict with PR 10653 (typed readings) is settled rightly.** `MidpointInBand` became `ReaderInBand` and holds the containment door's margin or the meeting reader's. The routes above still tell the user the right thing for each, and `RimWedgeRead::{LineCollinear, LineTraversal}` and `CoverCrossing` had no other reader.
7. **The record.** The meeting's verdicts are off the node's log, and the ledger (F54) says that a leaf with a cut its witness lacks parts from it at the pieces. Is that so where the extra cut makes a piece that is read, with the same answers, as the one it was cut from? No union on a rim certifies over a box today, so judge it by reading.
8. **The new rows can go red** for what their docs say, and the rows restated from a line to a rim still pin what they pinned. One deleted row (`a_boundary_midpoint_on_a_line_is_not_placed`) is said to be covered by two others. Is it?

**Weigh in the style lane:** Q1 (does anything else read where an edge meets a circle by a closed form of its own?), Q4 (who still relies on `rim_wedge` reading a line locus, on `segment_cross_point`, or on an ellipse edge being unread at a rim), Q2 (docs longer than what they defend), Q5 (`EdgeKindUnread` is no longer about an edge's kind), Q7 (`Locus` with a line arm that this module no longer reads).

**Known, not in this PR:** no union on a shared rim certifies over a box, on main either, since the rim's own vertex has no decided place in the order of the cuts (`work/boxfinish/a-union-on-a-shared-rim-never-certifies-over-a-box.md`). It is the next unit, stacked on this branch.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, at most 2 build jobs when memory is short, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, your draws and bodies on this head and on the merge base, and the mutants of claim 8. The author and hosted CI run the suites; don't run them whole.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/rim-crossings` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
