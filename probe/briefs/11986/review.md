You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11986, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A Boolean divides a face along a run of section edges, and has to put each other ring of that face (a hole, or an outline still being joined) into one of the two pieces. Where every corner of a ring stands on the run, main asked the middles of the segments still to be joined, and only straight ones had a middle. This PR gives a point inside every kind of segment, an arc too, and asks at 63 hundredths of its span, since a drawn fit touches at the middle. It asks the ring's own edges there as well. A ring put into the wrong piece is a wrong body, with nothing refused, so that is the fault to look for.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11986`, `.../issues/11986/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12.
- `crates/topo/src/boolean/join.rs` (`point_to_come`, `germs_leave`, `bool_connect`'s loop over the segments, `carried_seats`, `held_off_the_value`); `crates/topo/src/chord_join.rs` (`rehome_rings` with its doc, `ring_side`, `ring_edge_points`, `ring_middles`, `carried_arc`, `carried_chord_spec`, `point_inside`, `Together`, `StillToJoin`); `crates/topo/src/loop_side.rs`; `crates/topo/src/boolean/fate.rs` (`rehome`, `Owed`, `Run::owed`).
- The tracker rows of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **One point of a segment speaks for all of it**: it crosses the run nowhere between its ends. The argument is in `rehome_rings`' doc. Look for a segment that breaks it: two sections of one pair of faces that meet away from a node that the table holds; two that touch and change sides at a higher order; a run that holds an edge in part under the segment (a ruling or an arc shared over a stretch, not a touch); a segment along an edge of the other solid where the run rides that same edge's carrier.
2. **A segment along an edge is that edge from end to end** (`GermLocus::Edge`). Is it so where the edge has more than two sites, is a closed edge with one, or was parted on the way? A point of the edge outside the segment can lie on the other side.
3. **The arc read early is the arc that is joined.** The sites, the germs' halves and their face are read from a body that later joins change. Loops cut twice and four times by the run, both arcs of one circle in one polygon, a one-site loop, a component seated at one of the two sites, a node at an end.
4. **Asking early costs no operation that main builds.** A refusal of the early reading goes out through `?` although another segment of the polygon would have placed the ring. The body holds that the segment's own join asks the same. Does it, when that join starts at the other site, or on the other solid?
5. **The whole record over a box**: what stands on it from a point asked early, against each member's, verdict for verdict, at `Interval` and `Sym<Interval>`: the plug sliding, growing by a bulge, turning; boxes over which a touch parts and closes, and over which the point itself crosses the run. The interval row asserts that a body comes out, and compares no record.
6. **The point off the middle.** Poses in which the 63 hundredths are the touch, exactly and by 0.3, 0.9, 3 and 30 tolerances: the ring must go right or refuse. The middle and the point of one edge on two sides of the run (which the claim says cannot be) must not be settled by whichever comes first.
7. **Users' solids, at a point and in every order of the join's list** (`join_segments_in_order`), against main built from the merge base: plugs of arcs and lines in round, square and D-shaped holes; a key in a keyway; a gear-like plug that touches at many places; the same with DRAFTED, CONICAL, SPHERICAL, TOROIDAL and LOFTED sides, and with an ELLIPTIC side (a leaned cylinder, which main has cut since PR 10976, after this branch's base: merge main into your own worktree for that family); plates flush, sunk, standing out and tilted. The author's documents have upright walls alone. Four operations, both operand orders: volumes against your own integral, `validate_pseudomanifold`, a second operation on the result. A right answer of main's lost, or one wrong body, is a MAJOR.
8. **Nothing else moved**: `carried_chord_spec` is what it was after `carried_arc` was cut out of it (the order of its readings and refusals too); the plane split and the fate cut read as before wherever they answered before.
9. **The rows can fail.** The author's mutants were run before the point went off the middle. Run them again on this head (no point on an arc, the chord's point, the ring's own edges by their middles alone), and three of your own.

**Weigh in the style lane:** Q1 (three doors for a point inside something: `inside_span`, `inside_chord`, `ring_edge_points` beside `ring_middles`), Q3 (the interval row), Q4 (who relied on `middle: None` for an arc), Q7 (`StillToJoin` as a slice and a closure by index: is there a plainer form), and the length of the rows (21.9 s and 8.7 s: what would less of them miss).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts. Prefer the foreground. Never end a turn with a run pending. Other agents share the machine.
- What is enough: a small crate of your own outside the workspace that uses topo's and sweep's public API and `test_support` (a probe crate to start from: `boxfinish/probe-11920-chains` at 23bddc50d96cddaf16deaafebd855ae6a090fe9b, `probe/rv-lab2/`), and topo's unit tests for the readers, by name. topo's test binary takes 8 to 13 GB in rustc: one job, `CARGO_PROFILE_TEST_DEBUG=0`. Don't build sweep's `all` test binary, and don't run whole suites: they are hosted.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push nothing. Keep rows and probes worth keeping as commits in your worktree, and name them in the report. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub. A MAJOR goes to your dispatcher at once, before the report.

## Report

Your final message, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.
