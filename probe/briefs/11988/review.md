You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11988, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer. The PR mends a red on main, so it goes ahead of other work: report as soon as claims 1 to 4 are settled, and say what of the rest you left.

**The setting.** Two curved solids that lie within the tolerance of each other are one solid. Where a shell has no point off the other solid, the kernel asks which side each face takes beside its edges, and where no edge says, whether the shell's faces cover the other's. PR 11872 read that side over the edge's whole length, PR 11935 asked two caps for shared area by their rims alone, and a ball and its copy half a tolerance off refused. This PR reads the side no farther out than the faces bend, and asks a point well inside both caps first. **A reading that is now too short lets a pair that really parts, or crosses, pass for one that lies together: that would be a wrong body with nothing refused, and it is the fault to look for.**

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11988`, `.../issues/11988/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12.
- `crates/topo/src/boolean/join.rs` (`beside_line`, `within_the_bends`, `sheets_at`); `crates/topo/src/boolean/shell_witness.rs` whole, `beside_edges` and `covers` above all; `crates/topo/src/boolean/overlap.rs` (`region_meeting`, `meeting`, `within_both`, `place`); `crates/topo/src/stands.rs` (`planar_interior_point`, `face_interior_point`, `certified_in_face`); `crates/geom-brep/src/curvature_arm.rs`; `geom_core::ladder::climb_any` and `geom_core::k_stats::{step, answered}`.
- The callers of `region_meeting`: `descent.rs`, `holdings.rs`, `shell_witness.rs`.
- The tracker rows of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **A side that is no longer read never ends as a wrong body.** The arm is the LEAST bend of any direction, so on a thin solid it is tiny. Take a needle, a thin rod, a thin torus, a slender cone (radii 1e-2, 1e-3, 1e-4 beside lengths of 1 to 10) and its copy TILTED so that its far end is 3, 10, 100, 1000 tolerances off, or shifted lengthwise, or both: over the radius the tilt reads as nothing. What does each operation answer? A union of one volume where the two really part by more than the band is a MAJOR. The author turned copies too, and says that no curved body answers there past 3 tolerances: look at much thinner ones, and at two solids that are not copies (a rod in a hole that is a hair wider at one end; a slightly conical pin in a round hole).
2. **No right answer of main's is lost.** The arm is shorter than before wherever a face is curved. Draw poses in which a side shows at the line's length and not at the bend: long lines on small radii, small fillets beside long flat faces, lines near a cone's apex, a flat face meeting a wall at a small angle. Compare with main built from the merge base, both operand orders, four operations, volumes against your own integral. The author's families hold cubes, prisms and round tools: ask what they do not hold. Merge main into your own worktree for one family with an ELLIPTIC wall (a leaned cylinder, cut since PR 10976).
3. **A point well inside both faces is a sound proof of shared area** wherever `region_meeting` is asked. Its premise is the caller's: the two lie on one carrier. Check that premise at each of the three callers, and what the point says where it holds only within the band (two planes at a small angle, faces far from the origin, faces of a kilometre). Faces with rings, a slit, a pinch, a lone vertex, a needle outline; opposite senses; regions that are parts of a face (`sided()` is `None`). And the callers that ask `at_least` of something less than an area.
4. **One answer on the record.** `region_meeting` drops everything that stood beside an area: verdicts and what was left open. Compare WHOLE records of a box against its members over boxes where the point is found at some members and not at others, where the outlines settle it at some and stay open at others, and where the answer goes from an area to a line to nothing. A box whose record is its members' while some member answers otherwise is a MAJOR. The author holds that `climb_any`'s rule covers it: does it, for a question whose other answers are not a plain no?
5. **The arm over a box**: the faces that bend there are looked up near a point (`near().holding(q)`), and the least of them is taken by `min`. Can a box and its members see different faces, or different leasts, and record different answers with nothing open?
6. **The rows can fail.** Run the author's three faults on this head, and three of your own (the most bend for the least; `own` left out; the point's reading taken with the band's zero for its past).
7. **The new rows' sentences**: each tracker row's *Measured* and *Done when* hold; the two dated lines of `docs/OPUS-FIRST-LOG.md` say what happened.

**Weigh in the style lane:** Q1 (`within_the_bends` beside `within_carrier_bend`, `curvature_lever_arm` and the arms of `star::corner`; `within_both` beside `stands`' own ladder), Q4 (who relied on a side being read at the line's extent), Q5 (`beside_line`'s doc), Q6 (what the PR leaves: the corner, the spline sheet).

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
