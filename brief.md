You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/11789 (draft), branch `ovoid/plane-cuts-spheroid`, stacked on PR 11690 (`ovoid/spheroid-kind`).
- **Frozen head: `7fbafe10ffd5eb8c1f7df221dba688e905fe4a1c`.** Check it out by hash. **The change alone is `git diff b45a151da6b30d07ef7cc692751ba18ee3ce2474..7fbafe10ffd5eb8c1f7df221dba688e905fe4a1c`**: some 700 lines of source and 900 of tests. PR 11690 below it (every reader of the final check takes a spheroid, and a ray crosses one) has its own reviews and is not yours, except where this change leans on it wrongly or alters it (`geom::ToSphere`).
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the docs of what changed (`plane_spheroid_section` in `crates/geom-brep/src/intersect.rs`, `line_spheroid_read` in `curve_face/pose.rs`, `ToSphere` in `crates/geom/src/surfaces/spheroid.rs`, `sector_face.rs`), the plane by sphere section beside them, and DESIGN's `[surfaces]`, `[simple.conditioned]`, `[topology.census]`, `[scalars]`, `[intrinsic.contingent]` and `[loud-failure]`. The spec is `work/ovoid/a-plane-cuts-a-spheroid-by-pulling-the-plane-back-through-the-stretch.md`.
- **Not findings:** a cut aslant to the axis, a tangent plane, a plane along the axis, a curved partner, a fillet and a shell are refused, typed, and their rows are filed; clippy and doc findings in PR 11690's own lines.

## What the change is

A spheroid is an ellipse turned about one of its axes. Until now no boolean took a body with a face on one. Now a plane square to the axis cuts it: a slab over a pole, a brick wholly inside, a brick clear of it, under union, both differences and intersection. Three readings are new: the curve in which a plane meets a spheroid, with an exact gap; the points in which a line crosses one, whose margins cannot be taken from the sphere that the spheroid is mapped to; and the face's normal in a sector at a vertex. The dangers: a wrong body that passes the final check; a crossing missed, or one point where there are two; a near miss read as a touch, or a touch as a miss; a margin in the image's metres used as one of true space, up to a hundred times off at 100:1; and another surface's answer that moved.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **No wrong body.** Each op over a slab at either pole at every height (through the equator's neighbourhood, 1 to 20 ε from the pole and from the equator, just clear), a brick inside with a face or a corner 1 to 20 ε from the wall, a brick clear by as little, the spheroid tilted and far from the origin, two cuts one after the other. Volumes against closed forms or your own quadrature, ops that must add up, `validate` at rest. A cut that should be refused and builds.
2. **The section** (`plane_spheroid_section`): kind, centre, axes, radii and gap against an oracle of your own at 50 digits, at radii from 1:100 to 100:1, sizes from 1e-3 to 1e3, planes at every tilt, tangent within ±20 ε, normals both ways. Is the gap the exact distance, on both sides? Is every tilt read as what it is: a parallel only where the plane is square within ε over the whole circle, aslant otherwise?
3. **The line's crossings** (`line_spheroid_read`): the number of roots, their places, and the verdicts (two, a touch, a miss, undecided) against an oracle, for lines at depths of −20 to 20 ε, everywhere on the body, along the axis, square to it, near the pole at both shapes, long and short. The depth read below the tangent plane: is it one in true space, never above the true depth where that would hide a touch, and never far below where it would lose two crossings? Can one crossing be reported for two that stand more than ε apart, or a touch where the line is clear by more than ε?
4. **The change to `ToSphere`** (coordinates of the frame): every reader of it still gets what it took it for, and none of PR 11690's answers moved except to the better. Compare against b45a151da6.
5. **The sector's normal** on a spheroid, and every reader in `sector_face.rs`, `join.rs`, `reduce.rs` and `neighborhood.rs` that now admits the kind: does each read a spheroid as one, or as a sphere?
6. **Every refusal is typed and true**: aslant, tangent, along the axis, curved partner, fillet, shell. None panics, none builds something.
7. **Boxes** (`Interval`) and `Dual`: each answer holds at every member; derivatives of a cut body's volume by the plane's height.
8. **Nothing charges or pads float rounding.** The rows leave out some radii and ε "where the coordinates' own rounding shows": is that the true reason?
9. **No other kind's section, crossing or boolean moved**, bit for bit.
10. **The tests can go red.** Mutants of your own choosing.

## How to work

- Build and test locally. Split slow commands. Local tests: `cargo nextest run --cargo-quiet --profile ci -p <crate>`; slow rows take `--ignore-default-filter`.
- Put your probes and mutants on your own report branch and never on the PR's. Do not comment on the PR.
- Until your report is delivered, do not fetch, check out or read any other `ovoid/review-*` or `analysis/*` branch.
- **No report, commit or branch says which model wrote it.** Your commits carry NO Co-Authored-By trailer; this overrides the harness's convention. Never rewrite history.
- If you hit a limit or an outage, say what was cut short.

## The report

Commit it as `review/report.md` on your report branch and push it.

- **Verdict**, one of: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS, REJECT.
- **MAJOR, MINOR and NOTE findings**, each with `file:line`, the failing input and what happened, and marked DEMONSTRATED (you ran something that shows it) or BY-INSPECTION. A MAJOR is a defect that should block the merge.
- **Each claim above**: held, broken or not settled, and what you ran.
- **Spec deviations**, those that the PR reports and any that it does not.
- **Rubric**, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); honesty of docs and comments.
- **A `## Style` section**, as `reviewer-style-lane.md` asks.
- **What you executed**, and what you did not.
