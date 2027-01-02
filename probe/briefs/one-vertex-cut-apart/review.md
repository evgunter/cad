You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, the branch `boxfinish/a-corner-that-two-outlines-share-divides-its-face`, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch. A PR may be open for it by the time you read this; its body is then a hypothesis like this brief.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A face of a solid is to be one region. Where the boundary of a planar face comes to one point twice, and the face lies between the two passes, the boolean's last step (`crates/topo/src/boolean/cut_apart.rs`) divides the face there. It found such points by the operation's contact records alone. In a cut of a lump whose parts touch along lines, the operation has already joined the two corners into ONE vertex, so no record names the point; from two touches on, the gate then refused the body (`PinchCornerCrossed`). This change walks, after the records, every pair of corners of one planar face that stand on one point, asks the same `cuts_apart`, and where both corners are of one vertex parts that vertex into two. **A vertex parted where the material about it was one piece, a face divided that was one region, or a body whose pieces are left wrongly counted, is the fault to look for.**

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/DESIGN.md`, `[topology.tiers]`; `crates/topo/README.md`, "A face is one region", and what it says of a point that several vertices stand on.
- `crates/topo/src/boolean/cut_apart.rs` whole, `one_cycle.rs`, `loop_crossing.rs` (`cuts_apart`, `boundary_passes`, `meeting_open`), `slit.rs` (`close_strut`, `divide_across`, and who else parts a vertex: `EndCopy`), `euler` (`mev_null` at a fan, `kemr_minting`, `mfkrh_piece_minting`, `movefac`), `boolean/ops.rs` (`name_cut_apart`, `name_parted`, where `divide` is called in both pipelines, and what runs after it).
- The tracker rows of the diff.

This brief and the code's own docs are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **It acts only where the gate refused before, so nothing that builds can move.** Is a face that two corners on one point cut apart ALWAYS refused by main's gate? One touch between two cycles, a face with a record at the same point beside the unrecorded pair, a point that three or more corners share, a containment fallback, a body carried in from an operand that already has such a face. Compare main (the merge base, built) with the head over drawn bodies, whole answers: volumes, counts of solids, shells and faces, records, names.
2. **Parting one vertex is right for the material.** The two corners are of one vertex whose edges go round it in one turn. Is each of the two runs that the corners leave a cone of the material by itself? Look at a vertex where a third part holds on to both, at one that is an end of a ridge, at one that more than two corners of the face share, at two faces (top and bottom, or two at an angle) that are both cut apart at one vertex: `TwoFaces` is now asked of a joint alone, never of a parting (`v != w`).
3. **What is left is counted right.** "Material that held together there alone is then two shells." `movefac` is run over every shell of every solid. Are two outer shells in one solid two solids afterwards, where nothing else joins them, and is a void's shell left with its solid? Drive cuts that leave a plate in two or more pieces that met only at such points, and plates whose void is cut apart. Say what the same body is when it is built another way.
4. **Two vertices on one point, and no record.** After a parting the two vertices stand on one point and nothing records the touch. Is that what the rest of the kernel takes for a pinch: the validator at every tier, the next boolean (both orders, all three operations), a split, a fillet or a chamfer of an edge there, STEP out and in, the mesh? Is the same body alike, by records and names, where a record named the point (a union of the same parts) and where none did?
5. **An open reading left to the gate.** `on_one_point` drops an `Err` of `cuts_apart`, on the ground that the gate reads the same two corners. Does it, in every case, at every scalar? Where something was already divided, the records' road refuses `FaceCutApart` and this one goes on.
6. **Over a box**: `Interval` and `Sym<Interval>`, the box's answer and record against its members', at a touch that stays, one that opens, one that closes.
7. **Names.** The copy is a cone copy (`cone_splits`), in the order of the fusions (`after`). The names of the two vertices, the edges at them and the two faces: unique, the same in both orders of the operands and after a next operation.
8. **The records carried over.** A record that named the parted vertex is now stated of both (`settle` gives two cells). Is each of the two true? A record of an edge's inside on that vertex; of a face with it.
9. **What it costs**: every pair of corners on one point of every planar face, after every boolean, and again after each division. Count calls and time on a plate with 200 holes and on a lump of 50 touching parts.
10. **The rows can fail**: the author's faults on this head, and three of your own. One has to be the parting that leaves `movefac` out, and one the wrong run of edges taken (`he1` and `he2` exchanged).
11. **Length of the rows**: 10, 8.5 and 8.1 s. Say which cases no fault needs.

**Weigh in the style lane:** Q1 (`part_vertex` beside `slit.rs`'s and the zip's own partings, and `on_one_point` beside the gate's reading of the same corners: one question asked in two places), Q4 (the module header and every doc that says a record states the place), Q5, Q7 (`join` now does two things, by `v == w`).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts. Prefer the foreground. Never end a turn with a run pending. Other agents share the machine.
- What is enough: a small crate of your own outside the workspace that uses topo's and sweep's public API and `test_support`, and topo's unit tests for the readers, by name. topo's test binary takes 8 to 13 GB in rustc: one job, `CARGO_PROFILE_TEST_DEBUG=0`. Don't run whole suites: they are hosted.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push nothing. Keep rows and probes worth keeping as commits in your worktree, and name them in the report. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub. A MAJOR goes to your dispatcher at once, before the report.

## Report

Your final message, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.
