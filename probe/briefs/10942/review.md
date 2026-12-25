You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10942, at the FROZEN HEAD `afe01fd80f9be56966576fef69161b9d28b4735e`, against its merge base with main, `49b8ef250242b348cd8579eff1e32af93d0f34d3`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A document whose sizes vary is certified over a box of sizes: the kernel builds it once at a member (`f64`, the witness) and once over the box (`Sym<Interval>`). Every decision goes on a record. A leaf of the box certifies where every question was answered definitely and as the witness answered. A question left open makes the leaf split. Records that differ with nothing open refuse the leaf for good. So a reading that is kept open though nothing rests on it stops a good document, and a reading that is dropped though something rests on it certifies a wrong one. This PR takes three readings off the record, or makes them one answer: the ball cull of a circle against a surface (`EdgeFacePose::Clearance`), whether a circle is all on one side of another's plane (`EdgePairPose::PlaneApart`), and the window about a found meeting (`PairWindowRead::HoldsOnly`).

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-core/src/k_stats.rs`: `one_sided`, `OneSided`, `detached`, `splice`, `step`, `answered` and their contracts.
- `crates/geom-brep/src/curve_face/pose.rs` (`pose`, `posed`, `Cull`, `culled`, `arm`), `cross.rs` (`cross`, `met`), `curve_pair/pose.rs` (`conic_conic`, `transverse`, `one_side_as`, `extremes_as`), `curve_pair/pose/window.rs`, whole.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10942 --jq .body`, `gh api repos/evgunter/cad/issues/10942/comments`), and `work/boxfinish/a-union-on-a-shared-rim-never-certifies-over-a-box.md`.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **Where the cull is dropped, no member of the box was culled.** `Cull::settle(meets)`: `meets` is a pose `Lies`, `Tangent` or `Through`, or any meeting in the answer, a refusal's `found` included. Is every one of these true at EVERY member (a touch read within the band, a meeting beside the span's end, one found in one window of a refusal), and does each keep the whole conic within the cull's reach at every member? The cull is of the whole conic, and the pose of the span.
2. **`Apart` is one answer.** Where the rungs show `Apart` with no escalation, their record is thrown away and `Clearance: Positive` stands for it. Does any rung record something that a later question rests on, or a verdict that would have turned between two members that both read `Apart`? Can a box read `Apart` with nothing open while a member reads anything else?
3. **What stays open is enough.** A box over members of which some are culled and others not: find one that is closed and differs from a member's record, or that certifies over members with different answers. Draw boxes across the cull's reach, for each kind (circle and ellipse; sphere, cylinder, cone, torus), the surface seen from both sides, radii from 20 ε to 1e3.
4. **`one_side_as`**: two decided ends give the answer, on both sides or in the zero band included. Is `Ok(false)` right where the lower end is Zero and the upper Positive, and is that the same at each member? Whether an end in the gap is still open where it should be, now that the first `?` leaves before the second end is read.
5. **`HoldsOnly`**: `Positive` where the window holds, `Zero` where it does not, what was open kept in the second case only. The heart: can `holds_only` answer `false` over a box with nothing left open while a member answers `true`, or the reverse? Then the leaf turns for good. Can it answer `true` over a box while a member has a third meeting in the window?
6. **No `f64` answer changes**: meetings, poses, refusals and their kinds, on this head against the merge base, over drawn poses that you choose, near the band above all. `conic_torus` and `conic_quadric` no longer cull inside the arm: every caller of the arm goes through `posed`?
7. **The rows can go red** for what their docs say. Try mutants: `settle` always dropping, `settle` never dropping, the splice skipped, `Zero` and `Positive` swapped in `answers`, the old straddle.

**Weigh in the style lane:** Q1 (`one_side_as` beside `extremes_as` and `Extremes`; `pose` beside `posed` and `cross`, which settle the cull by two spellings of `meets`), Q2 (the prose that carries claim 1), Q4 (who else read `Clearance` as an escalation, or `Recedes`/`Ring` verdicts, tallies and ledger rows in `docs/predicate-dimension-audit.md` included), Q5.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, draws of your own for claims 1, 3, 5 and 6 in `geom-brep`, and the mutants. The author ran the fast sets of geom-brep, topo and sweep; don't run them whole. No driven document is owed: the union certifies only with the next PR.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/ball-cull` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
