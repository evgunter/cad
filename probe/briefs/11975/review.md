You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11975, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** When a Boolean joins its pieces, a chord may wall off part of a face while a *ring* (an inner loop, a hole's edge) still waits, and the join must say on which side of the chord the ring lies (*re-homing*). It draws paths on the wall and counts how often each crosses the walled-off piece's loop. For that it needs every edge of the loop as an arc known to lie on the wall. On a spline wall (a loft's side) main took only edges that are sections of the wall, so a loop that holds the loft's own rim, a circle described on the cap's plane, was refused `RingIslandUnread`. This PR takes an edge by what the body records of it: its description, or the chart row of its own side. A ring put on the wrong side gives a body that is wrong and may pass unseen, so that is the fault to look for.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11975`, `.../issues/11975/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12.
- `CertifiedArc` with its five constructors, `spline_crossings`, `spline_flips`, `path_resolution` in `crates/topo/src/ring_path.rs`; `spline_wall.rs`, whole; `run_loop_arcs`, `RingWall`, `path_ring_side`, `rehome_rings`, `IslandReading` in `chord_join.rs`; `pcurves/staleness_posture.rs`.
- The three tracker rows of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **A row is evidence.** `of_side` takes a side whose row exists, on the claim that a row is never one of another carrier, interval or chart. Look for a door that runs before or inside the join and leaves a row beside an edge or a face that has changed: a split edge, a merged or parted face, a face re-carried on another surface, a body carried, mirrored or grafted, a chart transposed or replaced. If one exists, build it.
2. **The side is this side's own.** `body.pcurve(he)` is asked of a half-edge of the loop that is read. A strut (an edge used twice by the loop), a seam, an edge shared by two faces of one surface: is the arc counted as often as the loop runs over it, and does a path across it flip as it should?
3. **No ring is homed wrong.** Every arc kind that now reaches a spline wall: line, circle, ellipse, open conic, spiric, spline, periodic spline; whole turns; an arc whose span is given backwards; rational walls, walls closed in one direction, walls with a side that collapses to a point; rims at both ends. Place rings beside each and compare with a sampled winding in the chart that is yours and not the author's. Clear ones and ones 2 ε to 1000 ε off. One ring wrong is a MAJOR.
4. **A path that runs along or through the rim** says nothing, and another decides: also where the ring stands near a corner of the rim, and where every path of the wall meets the rim. What does the join do where none decides: the same refusal by name?
5. **An edge up to a zero off the wall** (a rim is certified within the band, not on the wall): the author's row uses a round wall. A wall that bends sharply near its rim, a shallow angle between path and rim: can the parity be wrong?
6. **Users' cuts.** Lofts of rectangles, circles, mixed sections, three sections, cut by rods, blocks, forks and wedges that cross a cap's rim and break through a side, in every order the join may take (`topo::join_segments_in_order`), four operations: volumes against an independent count, `validate_pseudomanifold` on each result's own records, a second operation on the result. Main against head: refusals gained and lost, by word. One right answer of main's lost is a MAJOR.
7. **Over a box** (a parameter over a range, computed on as intervals): the whole verdict record of a re-homing beside a rim, box against members at the ends, the middle and at random. A box that is closed where a member reads otherwise is a MAJOR.
8. **`of_side` and `of_column` are two readers of one fact.** Can both answer for one edge and differ? Is an edge that neither takes refused by name?
9. **The rows can fail**: four mutants of your own, each alone; among them the twin's row in place of the side's, and a row taken where its face is on another surface.

**Weigh in the style lane:** Q1 (the evidence of lying on a surface: is it stated once), Q3 (the name `CertifiedArc` and what a fixture's `on_by_construction` certifies), Q4 (who else relied on a quadric's spline edge being a section), Q7.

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
