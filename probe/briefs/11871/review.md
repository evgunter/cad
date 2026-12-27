You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit, PR 11871, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Whether a wedge between two faces reads as tangent is decided at a length, the reach of its faces, bounded from below and from above. Two questions choose between sound bounds from above: whether the fold's arm is nearer than the cover (`FoldBinds`), and whether a face's cover holds the face's stored vertices (`HoldsPoint`). Both left verdicts on the record. Over a box they came out otherwise than at its members, so three rounded corners parted with nothing open. The PR takes both off the record where they are decided, asks a second reading (the point's residual on the surface) where the first is open, lets an open answer stand, and has a kept cover or reach put its open answer on every later reader's record. Whatever takes a reading off the record can certify a box whose members go different ways, or part a box from its members. That is the risk here.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11871`, `.../issues/11871/comments`).
- `crates/geom-brep/src/reach.rs` whole, with `decide_at_reach` and every caller of `ReachBounds::above`; `crates/topo/src/wedge_reach.rs` whole; `crates/topo/src/cover.rs`: `holds_points`, `part_of`, `minted_face_cover` and every caller of the three in the workspace.
- `crates/geom-core/src/k_stats.rs`: `step`, `ask_in_turn`, `undecided_in`, `Undecided::stand`, `sealed`; `docs/ERROR-DESIGN.md` E6 and E12.
- `geom_brep::implicit_residual`, and the covers' `distance_range` for a wall, a cone, a sphere and a torus.
- The tracker row that the PR closes with its "Done when", and `a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node`.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **"What is decided at the bound taken is on the record."** This is the whole reason that both verdicts may go. Find a caller for which it is false: one that reads `above()` and finds `None`, one that takes the bound and decides nothing, one that keeps the lever and uses it later, or one whose decision came out at the bound from below and never says that the other bound was missing. For each caller name the verdict or escalation that stands in for the two. A box and a member that take different bounds and leave alike records with different answers: a MAJOR. So is a pair that leaves records that differ with nothing open.
2. **A point that the residual reads held is never off the cover.** Check the algebra in `part_of`'s doc for each of the four kinds, inside and outside, near a cone's apex and on its other nappe, for a torus near its axis and on its inner side, at a `K` near 2 as well as 10, and with the charge that the distance takes off (`distance_toward_zero`) at far origins (1e3, 1e6) and at the least ε. Is a face's cover always a part of its surface for these kinds, a wall trimmed to a window, a sphere's or a torus's patch included? `None` is passed or comes from `surface().ok()` in places: right in each?
3. **The two ways in turn, box against members.** The box's distance is open and its residual decides OFF (a cone's looser cover), where a member's distance decides HELD: the box has no bound and the member has one. Does anything stay open on the box's record, or does it part? Then the other way round, and a member in the gap of one reading and not of the other. Whole records, at the corners, the middle and at random, `f64` witness included.
4. **`Kept` says the open answer to every later reader, and nothing else.** Which kept value that rests on a cover does NOT go through it (`Farther`, `stations`, a joint's reach, any cache above `WedgeReach` that keeps a lever or a decision)? Is a re-raised escalation ever put on the record of a reading that did not use the bound, so that a box which certified is now open? Does the first reader's record hold it once, or twice?
5. **Nothing that main certifies is lost.** An undecided point used to be let go in silence (its escalation superseded) and now stands. Drive documents whose faces' vertices are on a wall only to a rounding: revolved and swept walls, cones, tori, elliptic cylinders and spheroids (where the residual has no say), a radius, an angle and a height boxed in turn, turned and far from the origin, main against this head. A document that main certifies and this refuses or splits further: a MAJOR.
6. **The rows can fail**: the body's two mutants on THIS head, and two of your own, one that lets an open point go in silence in a cover made at a mint (`minted_face_cover`), one in `FoldBinds`.
7. **It holds on today's main.** Merge `origin/main` in a scratch worktree, compile it, tests too, and run the changed files' rows there.

One search of your own: drawn wedges between a wall and a plane, a wall and a wall, a cone and a plane, their reach at, below and above the fold's arm, box against members, before and after, counted in both directions.

The body says of three editor-core rows that they lack one or two frames against main and that it did not confirm why. Run each three times on one build and say whether the count moves by itself.

**Weigh in the style lane:** Q1 (does "is this point on its face" have one reader now?), Q2 (the length of the docs of `holds_points` and `part_of` against what a reader needs), Q3, Q4 (who counted these verdicts), Q7 (`holds_asked`, a counter that production code calls under `cfg(test)`).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts and the timings. Prefer the foreground. Never end a turn with a run pending.
- What is enough: geom-brep's and topo's unit tests for the readers and the hunts, and a few driven documents in editor-core for claims 1 and 5. topo's test binary takes 8 to 13 GB in rustc: one job, no debug info (`CARGO_PROFILE_TEST_DEBUG=0`), and put what you can in a small crate of your own outside the workspace. Never build sweep's `all` test binary. Don't run whole suites.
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
