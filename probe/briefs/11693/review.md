You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11693, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** After a Boolean, each face of the result is named for the operand faces whose area it holds. The Boolean merges faces that lie in one plane, and may then part a merged face along a line (where a groove's apex touches it from below). A record says which face a piece's KEY came from; readers took it for what the piece's REGION holds. So half of a trimmed top was named for a step that it does not touch. This PR reads the finished pieces of such a face, by area, against the operand faces that were merged (`PartedRegions::read`), once, and makes `FaceDescent::held` the only reader.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/ERROR-DESIGN.md`, E6 and E12.
- `crates/editor-core/src/names/README.md`: N2, N3 and what they mark *Not yet*.
- `crates/topo/src/boolean/descent.rs` and `holdings.rs`, whole; in `ops.rs` `boolean_op_given`, `name_parted`, `BooleanNaming`, `merge_rows` and `merge_after_parting`; `overlap.rs`: `region_meeting`, `RegionMeets`, `CarrierRegion`; `discard.rs`: `LostRegions`; `material.rs`: `Through`; `nary.rs`: `MemberLineage`, `lift`.
- `crates/editor-core/src/names/emit_topo.rs`: `name_boolean`; `crates/editor-core/src/checks/at_rest.rs`: `components`, `crossing`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11693 --jq .body`, `gh api repos/evgunter/cad/issues/11693/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **"For every other face the two agree"**: a face that was not parted, or whose merge joined pieces of one operand face, holds exactly what the record says. Find a face for which that is false: a merge whose glued piece was later cut away, a face parted twice, one parted and then merged with a face of the other operand, a face that a substitution or an uncut row touches as well, curved carriers (a cylinder's faces merged and parted), and a result that is fed to a second and third operation.
2. **`parted_groups`** follows merges and partings in any order. The body says that no row reaches the second merge. Build one that does, through whole operations, or show that none can.
3. **Area against touch.** A piece that meets a group's face along an edge only, or in a strip thinner than ε, or between ε and 10 ε: what is it named for, is it the same from either side and from each first corner of the profile, and is a refusal typed? Drive it with the step's foot moved to within 0.1 to 20 ε of the groove's apex.
4. **The panics.** `descend_face` in `emit_topo.rs` is `unreachable!` where a face that is not read as merged holds several, and `Holdings::of_records` has another behind `all_read`. A substitution row adds held faces to a face that no merge touched: can one reach the first? Any user document that reaches either is a MAJOR.
5. **Over a box**, `region_meeting` may leave a question open where every member decides it. Then `held` is refused. Does the drive split such a leaf, or refuse the document whole? The author has no row for it. Make one: the least document with the groove's apex position, or the step's width, boxed at ±1e-3 and ±1e-6; and compare what the box names with what its members do.
6. **The fold's lineage takes the whole group.** "One too many is harmless there." Find a fold in which it is not: a verdict handed to a step for a face that does not hold it, where the step then builds other than it should.
7. **`crossing` and `components` in `at_rest.rs`** now take every held face where they took one. Is an error string the right answer where a holding is unread, and does an answer of the at-rest check change for a body that no parting touched?
8. **A name that main has right is kept.** The body counts no golden moved, and four drawn families. Draw another: two grooves far apart, a groove across a step's corner, holes in the merged face, bars at a tilt and far from the origin; ε 1e-9 and 1e-6; and each document again with its profile started from another corner. Count right, wrong and refused against main in both directions, by areas sampled without the kernel's readers.
9. **The silent shrink that the body owns up to** (a selected edge that now covers one half). Is it exactly BORDERS' open row, and does nothing else that was refused on main now build something that the user did not ask for?
10. **What it costs** where no face is parted: nothing? And where one is, on a large merged face with many members.
11. **The rows can fail**: two or three mutants that the body does not list.

**Weigh in the style lane:** Q1 (`held`, `among`, `whole`, `source`, `clone_source`, `lost`: is one of them the question, and are the others its parts? `Holdings` beside `PartedRegions`; `lost_parts` for a pair and for a fold; `CameFrom`), Q2, Q4 (who else, in prose or in code, relied on a fragment row saying what a region holds), Q5, Q7 (the reading is stored on `BooleanNaming` and must be made after the naming is final: does a type hold that order, or a comment?), and the new gate script: does it earn its place beside a private field?

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one harness in `topo` for claims 1, 2, 3 and 8 and one through `editor-core` documents for 4, 5, 7 and 9 (each built once, at main and at the head); the mutants on `parted_merge_rows`. The author's harness is on `boxfinish/face-names-probe`. topo's unit-test binary is large: `-j 2`. Don't run whole suites: the hosted runs are in the body, and a slow one is still coming in.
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
