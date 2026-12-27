You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit, PR 11747, at the FROZEN HEAD that your prompt names. The PR is built on another, unlanded stack (PRs 11156, 11167 and 11263, reviewed apart). Your diff is `git diff $(git merge-base origin/boxfinish/ring-stack-fix-3 <head>) <head>`, and "the base" below is that merge base.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Where a Boolean keeps one of two flush faces, the other ("dropped") is divided along the kept one's edges, so that each piece is kept or dropped whole. This is a *fate cut*. The base refused, with a kernel-defect text, where a kept edge ended inside an edge that already divides the dropped face, or ran along several. This unit walks each kept edge along the division from both ends and draws one chord for what is left; breaks a division's edge where a kept edge ends inside it, on one side only; and parts kept edges of two lumps that overlap along one line at each other's ends. The risks: a wrong body or a wrong name with no refusal, the two sides of a section that no longer agree, an ordinary operation now refused by a new question, and an answer that hangs on an order.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/DESIGN.md`, `[one-way]`, `[verdicts.apart]`, `[verdicts.bound]`, `[loud-failure]`; `docs/ERROR-DESIGN.md`, E1, E6 and E12; `crates/topo/README.md` where it speaks of fate cuts, null edges and discards.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11747`, `.../issues/11747/comments`).
- `crates/topo/src/boolean/fate.rs`: `cut`, `lay`, `part`, `broken_at`, `beside`, `back_to`, `lies`, `standing_with`, `piece_holding`, `place`, `Limit`, `FateCuts` and every caller of them; `finish.rs`: `discarded` with `broken`, `whole` and `kept_ends`; `discard.rs`: `discard_row`; and in `borders.rs` whatever reads a row's `edge` or `ends`.
- The rows of `work/boxfinish` that the diff closes and opens.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **Nothing that the base builds is lost or built otherwise.** The author's draws are wedges about one line on a slab, and a third of another lane's families. Author at least four families that are not among them: bolts and ledges of several shapes, a kept edge that is an arc or a conic beside straight ones, faces with holes and rings, lumps whose edges are nearly in line (1 to 100 band zeros, side by side and one behind the other), slabs at a tilt and far from the origin, a second operation on the result. Compare base and head at `f64` with the same draws: outcome, volume, face count, names. Both orders of the operands.
2. **What is newly built is right.** Volumes against a closed form or against the parts' sum; the at-rest census clean; each piece's names the faces that it holds. A body that is wrong and builds is a MAJOR.
3. **An edge broken on one side only is safe.** The carve, the zip, the discard, the borders and the names each read section edges: does any reader besides `finish::discarded` stand the two sides against each other, count them, or pair them by order? What of an edge broken twice, one broken by both operands' kept edges, a broken edge that a later division cuts, and an operation on the result?
4. **The walk is the same from either end and in any order of the runs.** `lay` walks from both ends; `part` lists stops as they come; `standing_with` repeats until nothing is added; `cut` lays the runs in turn, and a later one finds the chords of the earlier. Permute the join's segments and the kept faces (the ring lane's `join_segments_in_order` in sweep's test support does it): is the body, or the refusal, ever another?
5. **The two new questions are asked only where they are answered or owed.** `FateRead::RunOn` and `RunEnd`: is there a pose in the band of one of them that builds on the base, or whose answer another decided reading already settles? That is a new refusal, and a MAJOR where the pose is ordinary. Do both take the reach that their readings are good for?
6. **Over boxes.** Drive, through `editor-core` at ±1e-6 and ±1e-3 at the base and at the head, documents of your own beside the author's sliding wedge: a bolt on a plate with a ledge, a wedge sliding across another's end (so that a member has the end inside the edge and another has not), two wedges nearly in line. A certificate that a member contradicts is a MAJOR; one that the base gives and the head does not is a MAJOR too.
7. **What still refuses, refuses rightly and says so.** The four kinds of the body's table: is each on the base as the body says, and does "a chord divides nothing" as a limit ever hide a division that is wanted (the fallback leaves the face uncut and builds)? Compare a body so built with the same solid made another way.
8. **The rows can fail.** Mutants of your own on `part`, `standing_with`, `broken_at`, `lies` with copies, `whole` and the discard's reading. Which survive? The author says that three conditions of the walk were taken out since no document turned on them: look for one that does.

**Weigh in the style lane:** Q1 (`lies`, `beside`, `piece_holding`, `place` and `contain`'s placements: is one point's place read in more than one way?), Q2, Q3, Q5 (`Limit::DividesNothing`'s voice; the module's doc of `fate.rs`), Q7 (`cut`'s length and the order of its passes).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one harness over the public Boolean doors (a small example, or a test file of its own in `sweep`) for claims 1, 2, 4, 5 and 7, built once at the base and once at the head; one small program in `editor-core` for claim 6; the mutants on the new rows. Never build sweep's `all` test binary (about 9 GB in rustc). Don't run whole suites: hosted runs have them.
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
