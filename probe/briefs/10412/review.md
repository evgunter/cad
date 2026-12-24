You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10412, at the FROZEN HEAD `d76ccc8387593ebf4ae18060fe6b78b946f17306`, against its base `06754acc3b08bd7c7afd3a98665f2bb3799f4de6` (the head of PR 10287, on which it is stacked). Review the difference between those two commits and nothing of PR 10287's own, whose reviews are done.

This is a FULL review: claims to falsify, and the style lane. You are its only reviewer.

**The setting.** `geom_brep::curve_pair::pose` asks where two edges' curves meet. Two conics whose planes agree within the band go to `coplanar_circles` or `coplanar_ellipses`. A small circle's lean is unseen at its own size and is not over the metre to a large one's centre. `coplanar_circles` dropped the part of the centres' offset along the FIRST circle's axis, so with the small one first two closed circles that cross twice could answer `Ok` with no meeting: a wrong answer, on main, P0. The PR keeps that part in the constant of the harmonic, and reads the extremes and the roots from it.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-brep/src/curve_pair/pose.rs`: its page on two conics in one plane, `coplanar_circles`, `coplanar_ellipses`, `slant`, and whoever consumes `Range`, `RootsFrom`, `Pose`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10412 --jq .body`, `gh api repos/evgunter/cad/issues/10412/comments`).

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The harmonic is exact in either order.** `r₁² + d² + along² + 2r₁d·cos(θ − θ_hi)` is the square of a point of the first circle's distance from the second's centre, and its two extremes are read rightly. Where that distance is `r₂`, the point lies on the second circle to within the band. Bound what is left, with the lean at the largest the band lets through.
2. **No order answers with fewer meetings than there are**, for closed circles, and for ARCS, which the author's search leaves out. Search arcs whose ends fall near a crossing, the small one first and second, at `f64` and at `Interval`. A demonstrated answer that is short is a MAJOR.
3. **The branch before the harmonic.** Where the centres read no distance apart, the pair is `Concentric` or refused on `d + slant`. `d` is now one part of the offset and `along` the other. Can `along` be large there and unseen by `slant`? Then that branch has the same fault.
4. **`coplanar_ellipses` never had it**, for an ellipse against a circle and against an ellipse, in both orders. The body argues it from each point's level in the other's own plane. Check that argument in the code and with draws: a needle ellipse beside a large circle, a small circle on a large ellipse's flat side and at its tip.
5. **The least distance at zero** (each circle through the other's centre): `√(x² + along²)` at `x = along = 0`, at `Dual`, `Interval` and `Sym<Interval>`. Nothing that is read or recorded may turn undefined, uncertified or undecided there where the base decided it. The body says that the new rows were never red. Say whether they can go red, and for what.
6. **The page and the sweep.** The module page's new text says what the code does. The body's search for siblings judged most of some fifty lines from the line itself: open those in `geom-brep` and `topo` that drop a component along an axis and then measure a distance, and say whether any has this fault.
7. **The rows go red** with the base's line put back, each of the two that say so. Make at least four mutants of your own: `along` in the extremes and not in the roots, the other way round, the sign of the lean, the divisor.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- Push rows and harnesses worth keeping to `review/leaning-pair` (never merged). No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
