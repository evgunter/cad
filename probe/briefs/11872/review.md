You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit, PR 11872, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A Boolean places a shell of one operand that nothing crosses: inside the other solid, outside, or on its boundary. Main asks at points of the shell (one for each vertex, each edge, each flat face), and refuses `CoincidentShell` or `ShellWitnessExhausted` where each of them lies on the other boundary. The PR asks then beside LINES: the edges of the other solid's faces that lie in the shell's faces, and the shell's own edges. From the line's midpoint, square to it in the face, it reads which side of the other solid the face runs to, over every sheet that holds the point. A shell put on the wrong side is a wrong body with nothing open, and that is the risk here.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11872`, `.../issues/11872/comments`).
- `crates/topo/src/boolean/shell_witness.rs` whole; in `crates/topo/src/boolean/join.rs` `beside_line`, `out_of_boundary`, `sheets_at`, `holding_side`, `side_of`, `held_side`, `wedge_side`, `placed_in`, `seam_germ_side` and `resolve_roles_geometric`; `riding_edges` in `boolean/mod.rs`; `crates/topo/src/stands.rs`; `geom_core::ladder::climb_agreeing` and `Rung`.
- DESIGN's clauses `[one-way]` with its sub-clauses, and `[verdicts.apart]`; `docs/ERROR-DESIGN.md` E6 and E12.
- The two tracker rows that the PR closes with their "Done when", and the three that it files.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **No shell is put on a wrong side.** Hunt with an oracle of your own: volumes by a second route (the closed form, or points drawn in the shell and in the other solid and counted), on families that the four drawn sets do NOT hold. The body names its sets: prisms, plates, discs, rounded blocks. So take turned bodies (cones, spheres, tori, a lathe profile with a groove), bodies of several solids, bodies that touch themselves along a line or at a point, reflex edges, a shell in a void of the other solid, tilted planes, and poses far from the origin.
2. **A line that says nothing is right to say nothing, and one that speaks is enough.** First order only: a sheet that is tangent to the face passes as "along". Two sheets hold the point, one read out and the other tangent: `out_of_boundary` passes. One read in and another in the band: it answers in. Is each of these right, and is there a pose where one tangent sheet hides that the answer of the others is wrong? What does it do at a cusp, where two faces of the other solid leave their edge tangent to each other?
3. **The point is the line's midpoint, and the sweep has split every edge where it enters or leaves the other's faces** ("each leaves the other face at its ends alone"). Look for an edge that is not split so: an edge tangent to the face's rim, an edge that lies in two faces of the shell in part, a closed edge (a full rim), an edge whose midpoint is at a corner of the other solid. The body says what is missed is a refusal and never an answer: check it.
4. **`Across` is right for each edge**: `he_plus` for the shell's own, left about the face's outward normal; both ways for the other's. Edges whose curve runs backwards along its carrier, seam edges (both halves in one face), an edge walked twice by one loop, faces turned inside out by a subtraction.
5. **Two lines that differ refuse** (`ShellOpen::Parted`). The body says that no drawn document reaches it. Try to reach it with a valid input: a crossing that main's sweep misses, or a face that crosses the other boundary at a tangency. If you can, what should have been said there?
6. **Over a box.** Whole decision records, box against members (both ends, the middle, at random), with one length moving through the pose where a point of the shell passes over the other's edge, one member in the band among them. The ladder's readings are left when a line answers: is one dropped that a member answers otherwise? A box where one line is open and another answers takes the answer: can a member have the open line answer the other side? K = 10 and K near 2.
7. **`resolve_roles_geometric` hands in no settled pairs**, so a component that the join cut is still asked at its points alone. Is there a document where that refuses, or answers wrongly, for the reason that this PR cures? Look at main's behaviour and the head's.
8. **The rows can fail**: three mutants of your own that are not in the body's table, one of them in `side_of`'s `unread`, one in `riding_edges`.
9. **It holds on today's main.** Merge `origin/main` in a scratch worktree, compile it, tests too, and run the changed files' rows there.

Price: `riding_edges` lists the edges of each settled face in every operation, whether or not a shell asks. Time two flush bodies with some hundreds of coplanar faces, main against head.

**Weigh in the style lane:** Q1 (the two lists of lines, one question or two; `held_side` against `side_of`, `placed_in` against `sheets_at`; `riding` beside the reduction's edge-in-face contacts), Q2, Q4 (who else relied on `first_in_band`, or on "a shell with no point off is on"), Q7 (the `Option` of the settled pairs and its `unreachable!`), Q8 (`shell_witness.rs` as a whole: is the point ladder still needed first, now that lines are read?).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts and the timings. Prefer the foreground. Never end a turn with a run pending.
- What is enough: topo's unit tests for the readers, a small crate of your own outside the workspace that uses topo's and sweep's public API and `test_support` for the hunts, and nothing whole. topo's test binary takes 8 to 13 GB in rustc: one job, no debug info (`CARGO_PROFILE_TEST_DEBUG=0`). Never build sweep's `all` test binary whole; copy the rows' file into your own crate. Don't run whole suites.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push rows and probes worth keeping to the branch that your session names (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
