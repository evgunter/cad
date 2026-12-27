You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11964, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A shell or an offset moves faces, and each corner of the body is found again: it is a root of the third face's implicit form along the edge of the other two, sought by a Newton iteration from the old corner. An edge can cross a round wall twice, in and out, and the Newton can land on the other crossing. `kept_root` then has to find the corner's own. This PR asks each crossing's *sense* (in or out: the sign of the sine at which the edge crosses) as a question of its own, and looks to both sides of the old corner on a wall that a line crosses at most once in each sense. A document's parameter may range over a *box*, computed on as intervals; a *member* is one value in it, at `f64`. A box is certified only if nothing is left open and its record (the list of verdicts) is its members'.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11964`, `.../issues/11964/comments`).
- `crates/topo/src/offset_derive.rs`: `analytic_root`, `kept_root`, `old_sense`, `own_crossing`, `only_one_of`, `crosses_once_each_way`, and every caller of `kept_root` (what each does with a `CornerVerdict` and with an escalation).
- `geom_brep::curve_face::cross()` and what a `Meeting` says; `crate::cover::piece_reach_bounds`.
- `docs/ERROR-DESIGN.md`: E6 and E12.
- The tracker rows of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **No wrong body.** Draw blocks with a groove or a boss of each kind of wall (cylinder, elliptic cylinder, sphere, spheroid, cone, torus) across an edge that is a line, a circle and an ellipse, shallow and deep, moved in and out, all faces, one side alone, and shelled. Hold each body that builds to the same one cut afresh in its moved place, by volume and `validate_pseudomanifold`. The author's draws are of a cylinder and a torus across straight edges: look first at what they do not hold.
2. **`crosses_once_each_way` is true** for every pair that it says yes to. A circle or an ellipse on a plane: two places at most, but over a whole turn read as a stretch about the seed, can one crossing be met at both ends of the stretch, so that two of one sense refuse a good corner? A line on an elliptic cylinder or a spheroid that is nearly flat?
3. **The corner found is the corner's own.** On a wall crossed once in each sense the corner past both crossings is taken from either side. Is there a move by which the corner's own crossing vanishes and comes back (the edge leaves the wall and enters it again), so that the answer is a corner that no motion of the body gives? What does the body then do?
4. **What refuses now and built before.** The sense at the root found is now asked by itself, and an answer in the band there is an escalation, where the old product in the band kept the root. Look for a body that main builds and this head refuses: shallow crossings a few ε deep, edges short enough that the lever is small, at ε 1e-9, 1e-6 and 1.37e-12. The body says that main's 132 are identical; does its draw hold such a pose at all?
5. **The answer in the band at a point is off the record**, by the reason that the choice is the Newton's there. Is that reason true for a member of a box whose old sense is decided the other way, or whose box is undecided? Read what `old_sense` leaves at `f64`, at `Interval` and at `Sym<Interval>`, and whether a box and its member can differ with nothing open.
6. **Two of one sense, or a next one of the wrong sense, refuse.** Can a touch in the band between two crossings, a run along the wall (`Lies`), or a crossing at the end of the stretch make a good corner refuse so? Which words does a user then get, and do they say what is wrong?
7. **The stretch.** `far` is the edge's reach from below, from the seed. The body names one false refusal by it (an edge that grows by more than its own length). Is there a false ANSWER by it: a crossing beyond the edge's reach that is taken, or a nearer one of another part of the wall?
8. **The rows can fail**: mutants of your own beside the author's six, each alone, and at `CAD_TOLERANCE_EPS` 1e-9, 1e-6 and 1.37e-12.

**Weigh in the style lane:** Q1 (does another place find a corner again by its sense, the chamfer's or the fillet's, `replace_face.rs`, `offset_axial.rs`?), Q2 (the docs of `kept_root` and `own_crossing` carry an argument), Q3, Q5.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts. Prefer the foreground. Never end a turn with a run pending. Other agents share the machine.
- What is enough: a small crate outside the workspace for bodies and documents, and, for what is private to `offset_derive.rs`, rows beside the PR's in `topo`, whose test binary takes 8 to 13 GB in rustc: build it once at a time and only if the box has the memory. Don't build sweep's `all` test binary for a hunt, and don't run whole suites: they are hosted.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push nothing. Keep rows and probes worth keeping as commits in your worktree, and name them in the report. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub. A MAJOR goes to your dispatcher at once, before the report.

## Report

Your final message, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.
