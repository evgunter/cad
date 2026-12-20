You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 9692 (`boxfinish/knots-weights-seal`), at the FROZEN HEAD named in your dispatch message: check that commit out and review it, whatever the branch does later.

This is a FULL review: claims to falsify, and the style lane.

**The setting.** PR 9104 (two-doors, merged) sealed how every geometry family crosses scalars. A family crosses by a sealed record walk (`MapScalar::walked`), whose closure body is private to `geom_core`. Test callers reach that walk through a test-support door. `Knots::lift` and `Weights::lift` were left public. Each took a caller's closure and re-read held knots or weights at another scalar without re-checking the structure. That could mint a knot vector `Knots::new` refuses, and at a dual a backwards knot run or a non-positive weight, which DUAL-DESIGN DL5.2 forbids.

**The change.** Both `lift`s are gone. Knots and weights cross only by the sealed walk, by the `f64` inclusion, by `Reads`, and by a test-support `fixture_at`. The NURBS walks in `geom` take a `Walk`, not a closure. Shipped callers moved:
- `edge_nurbs::entered` → `NetLift`;
- `ssi::enclose` → `Reads::read_brackets`;
- `carrier_net::curve` → `included::<Interval>()`.

## Read first, in full
- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding. Your report names which of its questions you exercised, and carries `sure` / `likely` / `unsure` on every finding.
- `memories/review-and-dependency-policy.md`, `memories/output-stability-as-justification.md`, `memories/refusal-text-is-not-cause.md`.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/DESIGN.md` `[loud-failure]` and `[failure.taxonomy]` (no plain `assert!` in non-test code). DUAL-DESIGN's DL5.2 (find it with `git grep -n DL5.2 docs crates`).
- PR 9104's body and its compile-fail pins (`gh api repos/evgunter/cad/pulls/9104`): the shape this change completes.
- The unit's brief, `probe/briefs/unit-knots-weights-seal.md` on branch `boxfinish/briefs`.
- The row, `work/boxfinish/knots-and-weights-lift-cross-scalars-unchecked-outside-the-sealed-walk.md`, on the head, including its 2026-12-19 addendum.
- The PR: its body and its diff against the merge base with `origin/main`. The body is the author's account, and everything below is the dispatcher's: both are hypotheses to check against the tree. Correcting either is a finding in its own right.

## Claims to falsify
1. **No public door crosses held knots or weights by a caller's closure.** Try to write, in a crate outside `geom_core` (a scratch crate or an integration test), code that crosses `Knots`/`Weights` to another scalar by a closure you choose. Look at:
   - `Stated` (each `fixture_at` wraps its closure in it). Is it reachable outside test-support? Is any `Walk` implementable outside the crate?
   - the `test-support` feature. Can a downstream non-test build turn it on, for example a crate that depends on `geom_core` with that feature in `[dependencies]`, or feature unification across the workspace? If so, say what reaches it.
   - `MapScalar` / `Included` / `Reads` impls on the families that hold knots or weights.
   - `Weights::from_point_parts`. The author filed it as P2 on `nurbs`, as a public unchecked constructor. Is it a door through this seal, which this PR should close, or a separate hole as filed?
   A DEMONSTRATED crossing by a caller's closure in a non-test build is a MAJOR.
2. **The compile-fail pins fail for the stated reason.** Each `compile_fail` doctest in `knot_values.rs`'s module docs is said to fail with E0277 or E0599, beside a compiling twin. Run them. A `compile_fail` that fails for an unrelated reason (a typo, a missing import) is a pin that pins nothing. Mutate the seal (make one door public again, or add a blanket `Walk` impl) and say which pin goes red.
3. **Values unchanged.** `every_nurbs_walk_reads_each_held_number_as_its_walk_states` is said to compare bit for bit, structure included. Check what it covers:
   - the inclusion `f64→Interval`;
   - the projection at `f64` and at a dual;
   - `read_brackets` and `point_values` at `Interval`;
   - the surface's inclusion.
   Is each NURBS walk the author lists (`NurbsCurve2/3`, `NurbsSurface`, `PeriodicNurbs3`, `SurfaceDescription::walk_by`, `ApproxSurface::spec_at`) under the row, at each scalar it ships at? Mutate one walk (cross the knots by a different walk, drop the weight crossing) and show the row reds.
4. **The shipped callers read the same values.**
   - `edge_nurbs::entered` by `NetLift`.
   - `ssi::enclose`'s knot read by `Reads::read_brackets`. The claim is that `Sym::bracket_read` is `from_certified`, so the bounds are identical at every scalar. Check it at `Interval` and at `Sym<Interval>` by execution.
   - `carrier_net::curve`.
   A moved bound or verdict outside the pins the body names is a finding.
5. **Duals.** `a_dual_image_a_caller_states_is_refused` covers three cases:
   - `map` moving a point, said to panic. Is that panic a plain `assert!`/`panic!` in non-test code? That is against `[failure.taxonomy]`, and a finding if new.
   - `new` on reversed dual runs (`KnotRunsNotIncreasing`).
   - A dual weight of −1 or 0 (`NonPositiveWeight`).
   The residual stated, not filed: `Knots::map`/`Knots::new` admit point-keeping, tangent-carrying knots at a dual. Is that consistent with DL5.2 as written, or does DL5.2 forbid it? Quote it.
6. **`NetLift`.** It is now a sealed `Walk<f64>`, built only by `admit_net`, and `Certifies` still bars duals. Check each, and that it reads the same numbers as the closure it replaced.
7. **The sweep.** Re-run the author's sweep for any public `fn` taking `Fn(T) -> U` across scalars (three passes, hit list in the body). Is any hit's disposition wrong, in particular QUAD's `ProjectedEdgeQ::of_image` (disposed, not filed)? A missed hit is a finding.
8. **The tracker and the text.** The row, the filed `work/nurbs/weights-from-point-parts-mints-certified-weights-unchecked.md` (right owner? right priority?), `lift.rs`'s list of shipped walks, and the module docs: does each say what is true? Does any doc still name `lift`?

## How to work
- Your checkout may be shallow: run `git fetch --unshallow origin` before any `git merge-base`.
- Use your own target directories outside the checkout: `CARGO_TARGET_DIR=/home/user/review-knots-target`, and a second for the merge-base tree. Set `CARGO_INCREMENTAL=0`. CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1` with `line-tables-only` debug.
- Use your own scratch directory (`/home/user/review-knots-scratch`), never the shared session scratchpad.
- Launch any job that outlives a 600 s call `setsid`-detached, and poll it in the foreground. Never end a turn with a job or a wait pending.
- Some rows need `RUST_MIN_STACK=8388608` (CI sets it).
- Mind memory: build ONE job at a time if a parallel compile is killed, and run tests with `--test-threads 4` or nextest `-j 4`. Reviewers in these containers have been OOM-killed.
- GitHub: `gh api` REST only (`gh pr …` porcelain is refused here), for reading.
- Main's slow set is red today on `certified_endpoint_census` alone. A red you meet is the PR's only if it is green on the merge base.
- Execute: probes, mutants, a differential of your own. A claim you only read is reported as read.
- NO Co-Authored-By trailer in anything you commit. Do not name yourself, your model, any model or any lane, anywhere. No email addresses or personal identifiers.
- A reviewer's useful rows go into the suite as ordinary tests. Push yours to the branch `boxfinish/review-knots-weights-seal`, and name each with what it is red under.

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
