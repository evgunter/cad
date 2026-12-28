You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11904, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A solid's face may touch itself at a point: its loop has two vertices there. The face's *corner* at one vertex spans from its own edge out to its own edge back, over directions where the other vertex's edges have already ended the face. What the face holds at the point is a set of *arcs*, each from an edge out to the first edge back. When a Boolean pairs two solids at a point, it *classes* each edge of the one as in, on or out of the other (`vtxfac::cone_classes`), from one cone of all the other's corners there; the classes go into the result's names. Main put whole corners in, and so read some edges wrong. This PR shortens each corner to the arc that it starts (`Pinches::held`). `partner_side`, which reads a vertex that touches a face beside its partner, takes the same corners.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11904`, `.../issues/11904/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12; DESIGN.md `[one-way.places]`.
- `crates/topo/src/boolean/pinch.rs`, whole; `crates/topo/src/link/README.md` and `link/arc.rs`; `vtxfac::{cone_classes, partner_side, Partner}`; `sectors::{BoolSector, BoundCarriers, given_side, fans, fan_sectors}`; what `Cone::gathered` asks of its corners.
- The tracker rows of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The cone holds each face once.** Two, three and four corners of one face at the point; two faces that each touch themselves there; both solids at once; a corner whose arc ends in its first piece, in its last, on a piece's bound, along a drawn divider; a corner of half a turn and more; a slit's edge there. Compare with a sampled truth of your own along each edge, and not with `point_in_solid` alone.
2. **What the shortened piece carries.** It takes `carried: None` where its last bound is another corner's edge. Is anything lost that a reader needs one order down: the start edge's curve, the partner's face? Use CURVED partners and curved edges: a rod, a cone, a ball, an elliptic or a loft's wall through the touching point, an arc among the edges of the face. The author's drawn families are flat. An edge that main classed right and the head does not, or an operation that built and refuses, is a MAJOR.
3. **`partner_side` with the shorter corners** never turns an operation that main builds into a refusal, or a wrong body. Vertices that touch a face, beside a partner that touches itself, all six operations.
4. **A face with a horn** (two edges on one ray that bend apart) is handed on whole. Is every class there the one that main gave, and is the *Not yet* in the module's text true of all such faces? Can a cone of cut corners of one face and whole corners of another fail to close?
5. **Names.** Documents whose names change against main: each new name is the right one, in both orders of the operands, and no name is lost. Second operations on the result.
6. **Over a box** (a parameter over a range, computed on as intervals): the same classes and the same whole verdict record, box against members at the ends, the middle and at random, also where the arc's end crosses from one piece into the next inside the box, and where a drawn divider lies within the band of the edge back. A box that closes where a member reads otherwise is a MAJOR. An edge back within a few ε of a piece's bound at `f64`: refused, or right.
7. **The rows can fail**: three mutants of your own, each alone; among them the piece found by searching from the other end, and the pieces after it left out.

**Weigh in the style lane:** Q1 (`arc::ends_in` beside `arc::place_in` and `line_on`: is one a second spelling), Q4 (who else reads a `Partner`'s sectors as the whole corner), Q7.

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
