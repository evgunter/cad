You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11982, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Where a straight edge, or a ray that sorts inside from outside, meets a cone, the reader solves `A s² + 2B s + C = 0`. For a line parallel to one of the cone's generators `A` is zero, and main refused. This PR asks two questions ahead of `A`: does the run stand clear of the cone, and does it go one way across it, in which case it has one root at most, read without dividing by `A`. It also makes *one* record of the three ways to the same answer (that test, two roots, a miss). Each edge that pierces a cone, and each ray cast at one, now takes this road, so a root missed, a root too many, a root off its place or a box that certifies over a member that reads otherwise are the faults to look for.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11982`, `.../issues/11982/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12; `docs/DESIGN.md` `[verdicts.bound]` and `[verdicts.apart]`.
- `crates/geom-brep/src/curve_face/line_quadric.rs` (`line_cone_quadratic`, `cone_factor`, `cone_stand_off`, `one_way`, `cone_root_read`, `cone_roots_read`, `line_cone_roots`, `roots_held`) and `pose.rs` (`Answers`, `past_a_bound`, `past_a_clearance`, `line_cone_read`, `ConeRead`); `quartic::quadratic_near_root`; `geom_core::k_stats::{one_sided, undecided_in, sealed}`.
- The readers of what they hand on: `cross.rs`, `crates/topo/src/solid_contain.rs`, `ray_walk::walk`, `side_reader::side_at_infinity`.
- The tracker rows of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **A run shown to go one way has one root at most, and a run shown clear has none**, for every member of what the numbers enclose. Both margins are lengths: the form over `cone_factor`, the greatest factor at an end of the run. Is that factor an upper bound along the WHOLE run (the run passing its nearest to the axis; across the apex's level; on the other nappe; a needle and a nearly flat cone; an apex a kilometre off; an origin far from the run)? A margin over the true one is a MAJOR.
2. **The root is on the locus within its slack**, for every slope of the line from parallel to square, at runs of 1e-6 m to 1e3 m, also where the discriminant's floor (`least²`) acts, and where the root sits at an end of the run. Check against exact arithmetic.
3. **Which nappe** a root lies on is asked later, of the point. Is that so at EVERY reader? A run that crosses the double cone on the wrong nappe must be no pierce of the wall; one that passes close by the apex, 0.3, 0.9, 3 and 30 ε off it, must refuse or be right.
4. **One question, one answer on the record.** Box against members at both ends, the middle and at random, WHOLE records, verdict for verdict, at `Interval` and `Sym<Interval>`: the line sliding, tilting through parallel, the cone's slope alone moving, the cone moving, the run's end moving across the root; boxes that hold a crossing, a miss and a touch together; ±1e-10 to ±1e-2. The author's draws are of random runs. Draw special poses on purpose: exactly parallel, on a generator, through the apex, tangent to the cone, a run ending on the wall. A box closed where a member reads otherwise is a MAJOR; one open where all its members read alike is a MINOR, with how often.
5. **`Moot` for a ray** rests on each caller dropping the ray's own record. The author names two callers. Is there a third, or a path of these two on which a ray's record stays?
6. **Users' solids at a point and over a box**: funnels, tapered tubes, countersinks, V-grooves and V-rings in plates and in rods, a draft on a boss, chamfered rims met by blocks, facing and stacked cones, a cone cut by a plane through its axis or parallel to a generator, a cone against a prism with an edge along or beside a ruling. Four operations, both orders. Main against head: refusals gained and lost by word, volumes against your own integral, `validate_pseudomanifold`, a second operation on the result. One right answer of main's lost, or one wrong body, is a MAJOR.
7. **The rows whose pin changed** from a refusal to a body hold the right body, and the row that still refuses (two countersinks side by side) refuses for the cause that it names.
8. **The rows can fail**: four mutants of your own, each alone, none of the author's twelve.

**Weigh in the style lane:** Q1 (does the cone now have more readers of one line than it needs: the clearance, the one-way test, the rungs, the quadratic near its root), Q3, Q4 (who relied on a parallel line refusing), Q7 (`Answers` with its three words for a clearance and for a crossing alike: does one doc serve both), and the length of the doc lines.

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
