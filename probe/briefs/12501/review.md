You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 12501, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer. About three hours; read first.

**The setting.** A Boolean glues two faces whose carriers touch along a curve, unless it is shown that the faces do not meet. Until now five points of the curve were asked and then a direction that parts the two. The PR reads what each face holds of the curve, and how near each face's edges come to it. **A pair read as apart that does meet, or that comes within the band of meeting, gives a body with an unrecorded contact, or a wrong one. A pair read as meeting that does not gives a refusal. The first is the fault to look for.**

## Read first, in full

- `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding, the second half of this review: name the questions that you exercised, and put `sure`, `likely` or `unsure` on every finding); `docs/prompts/implementer-discipline.md`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/12501`, `.../issues/12501/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12.
- `crates/topo/src/census/one_carrier.rs`: module doc, `stand_along`, `by_the_pieces`, `strip_beside`, `edges_beside`, `apart_along`, `parted_by_a_direction`. `crates/topo/src/line_runs.rs`: `boundary_cuts`, `line_runs_through_faces`, `pieces_in_face`. `crates/topo/src/touch_at_rest.rs`: `second_order_strip`, `tangent_line`, `touch_reach_of`. `crates/topo/src/boolean/glue.rs`: `decided_glue`. `crates/geom/src/cover.rs`: `segment_nearest`, `nearest_about`, `range_along`. `crates/geom-brep/src/tangent.rs`: `tangent_jet`.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **"A face holds a point of the strip only where it holds the curve or an edge of it comes within the strip", and then the pieces with the edges' extents cover all that it holds there.** The proof that a pair is apart rests on it. Look at the ends of the stretch (the strip past them, and a face that reaches round an end), at a face with no edge near and no point of the curve, at a closed wall, at a hole, at a lone vertex, at an edge that crosses the strip steeply between two stretches, at a circle's turn.
2. **One strip serves the whole stretch.** `strip_beside` reads how fast the carriers part at the stretch's first point alone. Is there a pair that reaches this door whose relative curvature changes along the curve (a cone's wall against a plane or a cone, a torus, a spline or a conic wall), so that the strip is too narrow farther on? Say which carrier pairs reach it at all. And over a box: the jet at a start that moves.
3. **`s²/2ρ` holds for the two carriers out to where the faces go**: two cylinders of nearly equal radius, nested, a wall of more than half a turn, and carriers that are tangent within the band only, with a tilt or a gap of their own.
4. **The pair is read as meeting by one shared point.** Where a point that the boundary's cut found in band is taken as held, can two faces that stand apart by more than the band be read as meeting? By less than the band, is a glue right?
5. **Box against members.** `edges_beside` picks its edges off the record, and says so to its caller by `sure`. Is there a box whose members keep another set of edges, or read apart by directions at some and by pieces at others, with a closed record that no member has? The doc says that the order of the readings is a price alone. Test that: swap the two.
6. **`segment_nearest`**: the new form at `Interval` and at a dual is an enclosure, no wider than it was where it was bounded, and `f64` moves nowhere, a segment of no length included. Who else calls it, and what of theirs moves?
7. **The numbers**: 200 flush rods of the lane's generator, main against head, and a family of your own that it did not draw (two rods beside each other with notched walls, a rod in a bore with a keyway at the touch, a ball in a socket for the circle's case, a wall that holds the line in two stretches). Volumes by closed form, both orders, a second operation on each result, at ε 1e-9 and 1e-6.
8. **The rows can fail**: the author's faults, and three of your own. The surviving fault that the body names: find a scene for it, or say why none can exist, and then what the guard is for.

**Weigh in the style lane:** Q1 (`pieces_in_face` beside `line_runs_through_faces`, which cut the same line by the same cuts), Q4 (who relied on the five points, or on an unread pair), Q6 (the two *Not yet*).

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
