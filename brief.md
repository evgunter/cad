You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/11910 (draft), branch `ovoid/touch-second-arc`, stacked on PR 11789 (`ovoid/plane-cuts-spheroid`) and holding PR 11774's branch (`ovoid/spheroid-measure`).
- **Frozen head: `b4be91e4492024c0614c8ee987cee8703f78065f`.** Check it out by hash. **The change alone is `git diff 89de688f4ba08bcb2bceff75e2f601401b0e1c6e..b4be91e4492024c0614c8ee987cee8703f78065f`**, some 1,900 lines, half of them tests. The left side is a commit made for this reading (on the branch `ovoid/brief-11910-base`): the two PRs below, merged, with conflict marks left in two test files. It does not build. PRs 11690, 11789 and 11774 have their own reviews and are not yours, except where this change leans on one wrongly or alters it. PR 11774 is getting one last push (a sound face refused where two edges go on nearly straight through their shared vertex; its interval's width): not findings.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the docs of what changed (`pcurve_cache/projected.rs` and `speed.rs`, `implicit::conic_spheroid_form`, `conic_distance.rs`, `curvature_arm.rs`, `ring_path.rs`, `chord_join.rs`, `boolean/slit.rs`, `spheroid_region.rs`), and DESIGN's `[surfaces]`, `[simple.conditioned]`, `[topology.census]`, `[scalars]`, `[intrinsic.contingent]` and `[loud-failure]`. The spec is `work/ovoid/a-plane-cut-aslant-on-a-spheroid-builds-with-its-ellipse-rim.md`.
- **Not findings:** a tangent plane, a plane parallel to the axis, nicks at an edge, a curved partner, a fillet and a shell are refused, typed, and their rows are filed.

## What the change is

A spheroid is an ellipse turned about one of its axes. PR 11789 cuts one by a plane square to the axis, so that the rim is a circle of latitude. Here the plane may lean: the rim is an ellipse, and a brick across the wall, one through the whole wall, an oblique half-space and a second cut across an earlier rim are to build under union, both differences and intersection. Each new reading maps the spheroid to a sphere, where the ellipse is a circle, reads it there, and carries the margin back. The map changes lengths by up to the ratio of the radii, which is 100 at the far end. The dangers: a wrong body that passes the final check; an edge certified with an image that strays from it; a conic read as on the wall that is not; a side read wrong beside a vertex; and another surface's answer that moved.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **No wrong body.** Every op, over bricks across the wall (at the equator, on and off the seam, near a pole, a corner or an edge of the brick 1 to 20 ε from the wall), through the whole wall, oblique half-spaces at every lean from square within ε to nearly along the axis, a second cut across a rim, and a third (no row makes one), the spheroid tilted and far from the origin, radii 1:100 to 100:1. Volumes against closed forms or your own quadrature, ops that must add up, `validate` at rest. A cut that should be refused and builds.
2. **The rim's envelope on the chart** bounds how far the image strays from the edge in the body's metres, at every ratio and lean, near a pole, and across the seam: against an oracle of your own.
3. **"On" for a conic**: a conic that stands 2 to 100 ε off a long or a flat body, by a shift, a scale or a lean, is never read as on it; one that is on it is not refused. The floor's side of the bound.
4. **Where a conic crosses, touches or misses a spheroid** (`curve_face`, `conic_quadric`): number, places and verdicts, against an oracle. The body says that a shallow crossing beside its own end is placed by its chord alone, and that no boolean reaches it: does one?
5. **The least radius near a vertex** (`curvature_arm::spheroid_radius_beside`) is under every radius that the side's reading can reach: a disc's poles, a needle's equator, long edges.
6. **A loop's side with an aslant edge** (`Stretch::side`) and the ring's paths on the image sphere: right side at every ratio, holes, seams, a pole inside, a path that grazes a hole in the band on one of the two bodies and not on the other. An edge that misses the spheroid is refused.
7. **Every refusal is typed and true.** None panics; none is for a pose that the body says builds.
8. **Boxes** (`Interval`) and `Dual`: each answer holds at every member; a cut body's volume by the plane's height and by its lean.
9. **Nothing charges or pads float rounding.** The rows leave out some ratios at 1e-6 and 1.37e-12: are the reasons given the true ones?
10. **No other kind's answer moved** (`slit.rs`, `chord_join.rs`, `sectors.rs`, `ring_path.rs`, `projected.rs` and `speed.rs` are shared with the sphere, the cone and the cylinder).
11. **The tests can go red.** The author's ten mutants were run before its last merges. Take your own.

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
