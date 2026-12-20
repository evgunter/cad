You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 9690 (`boxfinish/boxed-vector-walls`), at the FROZEN HEAD named in your dispatch message: check that commit out and review it, whatever the branch does later.

This is a FULL review: claims to falsify, and the style lane.

**The setting.** An extrusion along a vector held over a box (`(0, 0, [0.95, 1.05])`) stored exact caps but wall normals about 0.40 wide, because the `Vector` arm of `Course::wall_normal` (`crates/sweep/src/extrude.rs`) normalized by a length the box moves, though the walls' truth is fixed.

**The change.** The arm reads the vector in sketch coordinates and decides its normal component `nc`. It keeps `rise = |nc|` and `lean = (u·a + v·b)/rise`, and builds each line wall as the depth arm's frame spun about the segment's direction toward `(1, lean·w)`. A zero lean gives exactly the depth arm's frame. The obliquity gate reads `norm2(v·u, v·v)`. The `extrusion_wall_frame` decision is retired. Two rows pin it: the re-cut slab row (exact walls), and a new leaning-vector row (walls within 2× the truth's spread).

## Read first, in full
- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding. Your report names which of its questions you exercised, and carries `sure` / `likely` / `unsure` on every finding.
- `memories/review-and-dependency-policy.md`, `memories/output-stability-as-justification.md`, `memories/refusal-text-is-not-cause.md`.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/DESIGN.md` `[loud-failure]` and `[failure.taxonomy]` (no plain `assert!` in non-test code), and ERROR-DESIGN E1/E6/E12 on what a value over a box is (`git grep -n "E12" docs`).
- The unit's brief, `probe/briefs/unit-boxed-vector-walls.md` on branch `boxfinish/briefs`.
- The row, `work/boxfinish/a-boxed-vector-extrusions-walls-carry-the-vectors-width.md`, on the head.
- `crates/sweep/src/extrude.rs` (`Course`, the depth and vector arms, the obliquity gate) on the merge base and the head.
- The PR: its body and its diff against the merge base with `origin/main`. The body is the author's account, and everything below is the dispatcher's: both are hypotheses to check against the tree. Correcting either is a finding in its own right.

## Claims to falsify
1. **Every stored frame encloses every member's truth.** An exact-looking normal that misses a member is worse than a wide one. At `Sym<Interval>` (and wherever else a box reaches the arm), sample members of the box, including the ends and interior points, and check that each wall's stored normal and `u_ref` enclose that member's `f64` frame. Cover:
   - a normal vector;
   - a leaning vector (`(ε/2, 0, z)` and a larger lean, e.g. `(0.3, 0.2, z)`);
   - a downward vector (`nc < 0`);
   - a clockwise and a counter-clockwise profile;
   - a profile on a tilted sketch plane.
   A DEMONSTRATED miss is a MAJOR.
2. **`lean` divides by `rise`, which the box moves.** Say how wide `lean` is for a leaning vector over a boxed rise, and whether the walls' width scales as the body says ("within 2× the truth's spread"). Check that claim by execution at more than one lean. A vector whose `nc` straddles zero (parallel to the sketch, or a box that crosses it) must refuse loudly at the obliquity gate, never divide. Show it does, at `f64` and over a box.
3. **The obliquity gate.** The gate changed from `v − n·nc` to `norm2(v·u, v·v)`. Is it the same predicate at `f64`, and sound over a box? Do the rows that pinned the gate's refusals still refuse with the same named cause? Find a vector the old gate refused and the new one admits, or the reverse, and say whether that move is right.
4. **The retired decision.** `extrusion_wall_frame`, its recourse-roster entries and the `UnitVec3Error` mapping are gone. Is any failure path now unnamed, a panic, or a wrong error? Grep for every reader of the old name, including the docs and the recourse roster's tests.
5. **Orientation.** Are walls outward for both profile windings and both signs of `nc`, and does `spun_toward` turn the right way? Mutants of your own:
   - flip the spin's sign;
   - drop `lean`;
   - use `nc` for `rise`;
   - read the old normalized `v̂`.
   Say which row reds under each, and name any mutant no row sees.
6. **`f64` stability.** The author's bitdump differential moved one bit: a wall normal's `z` went from `-0.0` to `0.0` in `extrude_revolve_corpus`'s "square prism by vector". Does anything read the sign of a zero: a digest, a hash, a frozen record, an export, or a tour render (`lily.rs`)? Re-run a differential of your own over the vector-door suites.
7. **Arc walls and the strut.** Arc walls are said to be untouched, and the dated note on `work/strut/extrude-arc-walls-are-ruled-in-n-not-w.md` to say so. Is that so? The body says there is no strut-direction assertion. Is there a reader that would let you write one cheaply? If so, write it.
8. **Main's red.** `gate ok` is red on the slow set's `a_revolves_latitude_identity_is_symbolic_without_a_registration`: it reads `(true, 291, 570)` against its pin `(true, 291, 394)`. The author reproduced it on `origin/main` `553da751c4`. Confirm it on the merge base. Another lane is bisecting it; do not.
9. **The tracker and the text.** Two rows were filed:
   - `work/green/main-red-the-full-washers-numeric-count-reads-570-where-394-is-pinned.md`;
   - `work/lathe/a-revolve-axis-direction-carries-a-boxed-lengths-width.md`.
   Also read the closed row and the new and renamed rows' docs. Does each say what is true? Is the lathe row a real instance of the same class? Read `AxisFrame::sketch_direction`, and measure it if you can.

## How to work
- Your checkout may be shallow: run `git fetch --unshallow origin` before any `git merge-base`.
- Use your own target directories outside the checkout: `CARGO_TARGET_DIR=/home/user/review-vecwalls-target`, and a second for the merge-base tree. Set `CARGO_INCREMENTAL=0`. CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1` with `line-tables-only` debug.
- Use your own scratch directory (`/home/user/review-vecwalls-scratch`), never the shared session scratchpad.
- Launch any job that outlives a 600 s call `setsid`-detached, and poll it in the foreground. Never end a turn with a job or a wait pending.
- Some rows need `RUST_MIN_STACK=8388608` (CI sets it).
- Mind memory: build ONE job at a time if a parallel compile is killed, and run tests with `--test-threads 4` or nextest `-j 4`. Reviewers in these containers have been OOM-killed.
- GitHub: `gh api` REST only (`gh pr …` porcelain is refused here), for reading.
- Main's slow set is red today on `certified_endpoint_census` and on the full washer's count (claim 8). A red you meet is the PR's only if it is green on the merge base.
- Execute: probes, mutants, a differential of your own. A claim you only read is reported as read.
- NO Co-Authored-By trailer in anything you commit. Do not name yourself, your model, any model or any lane, anywhere. No email addresses or personal identifiers.
- A reviewer's useful rows go into the suite as ordinary tests. Push yours to the branch `boxfinish/review-vecwalls-weights-seal`, and name each with what it is red under.

## The report
- First, within ten minutes of reading this: one line to the orchestrator with your estimate of the time to the report.
- Then ONE message with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed; `session_id: session_013QoYWYDafoXFXBkoDoWM5w`), ≤150 lines:
  - the verdict first (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
  - MAJOR / MINOR / NOTE findings, each marked DEMONSTRATED or BY-INSPECTION, with its `file` and name;
  - spec deviations, reported vs silent;
  - the rubric: idiom/structure, test quality, doc/comment honesty, each 1–5 with one line of evidence;
  - a `## Style` section, per the style lane;
  - what you executed;
  - the rows you pushed.
- Then hold for a delta read.
