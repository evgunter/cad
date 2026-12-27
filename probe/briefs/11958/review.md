You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11958, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A document's parameter ranges over a *box*, computed on as intervals; a *member* is one value in it, at `f64`. A box is certified only if nothing is left open and its record (the list of verdicts) is its members'. Where two faces touch along a line, `geom_brep::shared_run` reads how far both run beside it, on each side, as an enclosure `[lo, hi]` of the first exit. A side whose boundary lies on the line all along it runs nowhere. Whether the boundary's stretches cover the line was a `bool` read from each end's own bracket; the PR reads it as one length in the scalar, `uncovered`, and picks between "runs nowhere" / "the covers' far edge" / "the quarter turn" by `select_le_zero`. What can go wrong: a run read shorter than some member's, so that two sheets that part or cross beside the line are taken for a touch; or a cover that members have and the box does not see, which leaves the run open for ever.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11958`, `.../issues/11958/comments`).
- `crates/geom-brep/src/shared_run.rs`: the module doc, `FaceRun::of_chart`, `SideRead`, `Sides`, `crossing`, `seam_sides`, `uncovered`, `shared_run`, `shared_run_by_side`; and who builds a `ChartBoundary` in topo (what a step's two ends are, over a box and at a member).
- `Real::select_le_zero`, `min`, `max` at `f64`, `Interval`, `Sym<Interval>` and the dual numbers.
- `docs/ERROR-DESIGN.md`: E6 and E12.
- The five tracker files of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **`uncovered` is at most zero exactly where the stretches cover the domain, at a member, and its box holds every member's.** Attack the chain: the least over chains of the widest gap, the passes and their end, the stretches' order by a bracket's low end, a stretch with no place (dropped), stretches run backward, of zero length, that contain one another, that start before the domain or end after it, twenty and more of them. Round the turn: a stretch longer than a turn, one that starts at the cut, one whose start crosses the cut within the box, negative and large starts, several that cover together only across the cut. Compare with an oracle of your own.
2. **A cover that every member has is seen over the box.** `select_le_zero` compares with zero exactly, and the unit row asks for no more than 1e-14. Over `Sym<Interval>`, does a ring whose start moves, or two steps that meet at a vertex whose place moves, read at or below zero, or a few units in the last place above it? In the second case the end is a hull, the run stays open at every width, and the leaf is refused as a sliver. Do it through `of_chart` and through a boolean, and not by `uncovered` alone. And at `f64`: two steps that share a vertex, whose images give its place a last bit apart, read the cap. The PR says that `f64` does not move; say whether that case is reached by a real body, and what it costs.
3. **`hi` bounds the first exit at every member.** In particular where the box straddles: `side.hi` is the far edge of covering boxes gathered over the whole box; `lo` with a box entered for some members only; a step that some members' boundary has on the line and others' off it by 0.5 to 3 times the tolerance (`on_locus` against `enter`: that choice is made by `structure_positive`, off the record).
4. **The hull leaves the run open, and nothing decides past it.** Is there a reader of `FaceRun::runs` or of `SharedRun` that takes a hulled end for a decided one: `lo` 0 and `hi` definite is `Straddles`, which the tangency's reader takes as an answer? Build a box in which some members have the cover and the hull's two readings still decide without an escalation.
5. **Nothing moves at `f64`.** The body's 25,000 draws hold which bodies, and which not (spheres, cones, tori, coaxial circles, seams on the line, holes, elliptic cylinders)? Draw those kinds, old against new, whole records.
6. **Boxes against members**, whole records, over the kinds that the body's draws do not hold, in both directions: newly certified, lost, parted. Move both ends of a shared line together, one end alone, and the edge's end across the line's end inside the box. A certificate over a member that reads otherwise is a MAJOR.
7. **`the_balls_seam_is_read_against_the_wall_once`** now counts seven poses. Is seven what the title claims, or only what came out? Does it hold at 1e-9, 1e-6 and 1.37e-12, and does an unrelated reading of the same name break it?
8. **The rows can fail**: mutants of your own, each alone: the gap clamped at zero; the passes stopped after one; the copies either side of the turn left out; the straddle reading only the cap, or only the cover; `off`'s pick dropped; ends read by their own brackets. At `CAD_TOLERANCE_EPS` 1e-9, 1e-6 and 1.37e-12.

**Weigh in the style lane:** Q1 (is there another reader of "do these stretches cover that run" in the workspace?), Q2 (the doc of `of_chart` is long, and one more rule went in), Q3, Q5; the cost of `uncovered` over a box with many stretches (each pass is square in their number).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts. Prefer the foreground. Never end a turn with a run pending. Other agents share the machine.
- What is enough: rows of your own in `geom-brep` beside the PR's, and a small crate outside the workspace for the booleans and the draws. Don't build sweep's `all` test binary, and don't run whole suites: they are hosted.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push nothing. Keep rows and probes worth keeping as commits in your worktree, and name them in the report. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub. A MAJOR goes to your dispatcher at once, before the report.

## Report

Your final message, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.
