You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11138, at the FROZEN HEAD that your prompt names, against its merge base with main (`git merge-base origin/main <head>`).

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel certifies a document over a box of parameters: it runs once on numbers (a member, `f64`) and once on enclosures (the box, `Sym<Interval>`), and a leaf of the box certifies only where both runs leave the same record of decisions and the box leaves nothing undecided. A run of a curve against a surface was asked first how it leans (is this line parallel to the cylinder? is the spiric's plane parallel to the other plane?), also where it stands far off, and over a box that lean may be undecided for ever. This PR asks first whether the run stands clear of the surface, by a bound that holds whichever way it leans, and says "clear" once on the record however that was found.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-brep/src/curve_face/pose.rs`: `clear_first`, `Answers`, `off_the_surface`, `off_the_wall`, `off_the_plane`, `culled`, `arm`, `Pose::meets`, `Touch::arc`. `curve_face/cross.rs`: `cross`, `unrested`, `met`. `line_wall_roots` in `curve_face/line_quadric.rs` and its callers. `curve_face/clear_run_rows.rs`, `walk_record_rows.rs`.
- `one_sided`, `OneSided`, `detached`, `splice`, `step`, `answered` in `crates/geom-core/src/k_stats.rs`; ERROR-DESIGN's E6.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11138 --jq .body`, `gh api repos/evgunter/cad/issues/11138/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The bounds are true.** The line's: over the run, its distance from the wall is at least the middle's distance less half the drift, inside the wall as well as outside. The spiric's: the height at the cover ball less the ball's radius times the planes' tilt. Also over a box, at each member, and where a frame's axis is not quite a unit.
2. **`Answers::Meets` lets an undecided clearance go**, since "no member of the box can have been shown clear". The clearance speaks of the RUN, and a point that the pose or a walk read may be of the CARRIER, off the run (`Pose::Tangent` with its touch past the span, `Through`, a walk's `touched`). Is there a line, a conic or a spiric whose carrier touches or crosses the surface far outside the run, whose run a member shows clear, and whose box answers `Meets`? The member would then hold one verdict and the box others, with nothing open: a leaf refused at once in place of split. Try each arm.
3. **"Nowhere, with nothing left open" is recorded as `Clearance +`**, also where the clearance itself was undecided, or decided NOT clear (a run whose bound is negative but which misses). Does every such answer hold of every member? Does any reader take `Clearance +` for more than "no point of the run is on the surface" (that it stands `Kε` off, say)? List the readers of `Pose::Apart` and of an empty `Crossings`.
4. **The verdicts dropped at a `Nowhere`** are of no use to anyone after it: a pose, a side or a K sample that a caller or a test reads off the record.
5. **No answer changed at `f64`, and no kernel path now gets `Miss` where it needs `NoInterior`.** The author argues by reading that one arm of topo's `reduce.rs` cannot be reached by a run shown clear. Follow it, with `wall_crossing` and its callers.
6. **A box answers as each of its members, or leaves something open.** The author drew 1,500 boxes. Draw your own, with the poses that theirs do not hold: runs that end on or near the surface, runs along a tangent line or a generator, runs longer than the wall is wide, a spiric beside its own bitangent plane, boxes from 1e-9 to 1e-1, at ε 1e-9 and 1e-6.
7. **The ray lane** (`line_wall_roots`): "where a ray's drift is in the gap and the ray stands clear, the drift leaves the record". Does the member whose drift is decided leave the same?
8. **The rows go red** for what the body says, by two or three mutants of your own that its table does not hold.

**Weigh in the style lane:** Q1 (is there still a second place that asks whether a run stands clear, `culled` beside `off_the_surface`, or `line_wall_roots` beside `clear_first`?), Q2 and Q4 (docs that still speak of a cull, or of the lean as the first question), Q3.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; a randomized hunt for claims 1, 2 and 6 in geom-brep alone; the reading for the rest; the mutants. Don't run whole suites: geom-brep, topo and editor-core are green hosted at 00b3dc7630e.
- Reds that main has too: say so by name, and go on. The PR's one conflict with main is in its own tracker row and says nothing.
- Push rows and probes worth keeping to `review/clear-first` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
