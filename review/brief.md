You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/10328 (draft), branch `ovoid/spheroid-kind`.
- **Frozen head: `a13b0fc0f26c9467ef0c667eaae345ffbaf2bfb3`.** Check it out by hash. Its merge base with `origin/main` is `3310c470c41219453c307a175be6600e46fc42e5`.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the spec `work/ovoid/a-spheroid-is-a-surface-kind-that-nothing-mints-yet.md`, and DESIGN's `[surfaces]`, `[sizes]`, `[verdicts]`, `[unrepresentable]` and `[simple.conditioned]`. Then, as code, `crates/geom/src/surfaces.rs` with the witness, `chart_point.rs`, `geom-brep/src/implicit.rs`, `pcurve_cache.rs`, `chart_singularity.rs`, and in `topo` `injective.rs`, `pcurves/mint.rs`, `pcurves_rings.rs`, `chart.rs` and `clearance.rs`.

## What the change is

A spheroid (a sphere stretched along its axis) becomes a kind of surface, with a chart, an inverse, a normal, a residual and two poles. Nothing outside tests can build one yet. Everywhere else that tells kinds of surface apart either gives the sphere's answer, where a stretch keeps the fact, or refuses as "valid, not built yet".

The danger is a place that takes a spheroid for a sphere, or for "anything else", and answers wrongly without a word. The next unit lets a revolve make one, and tessellation, volume, STEP and the plane cut follow. They will all trust this unit's census, so the census is the substance of the review.

Do not raise as findings: that a spheroid with equal radii is allowed (DESIGN `[surfaces]`, PR 10337, settled), or that the refused operations are refused.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **No site answers a spheroid wrongly in silence.** Make your own census with your own patterns, and do not start from the author's. Cover what the author says that its patterns could not match: kinds tested through helpers, macros, `mem::discriminant`, enums derived from a kind, strings, Python, TypeScript, the tools and `demos/`. For a sample of the wildcard arms that you choose, drive a spheroid to the site and see what it says. A body with a spheroid face can be made by hand in a test.
2. **Each fact answered as the sphere's is kept by the stretch.** The table of them is in the body.
3. **Each metric fact is a true bound, on the side that its reader needs**: `chart_stretch_sup`, `Placement`, `polar_arm`, `polar_arm_inf`, `azimuth_lever`, `azimuth_lever_inf`, `frame_defect`. Test them against dense samples at 10:1 and 1000:1, prolate and oblate, at `Interval` too, and over charts that touch a pole.
4. **The chart, its jet, the inverse and the normal agree**, up to both poles and across the seam, at every lane scalar, for radii from 1e-6 to 1e6 and aspects up to 1000:1.
5. **The residual is right.** Check each of the four statements in the body on its size, by measuring against a true distance that you compute yourself, and its sign, near the centre and the axis included. Does any reader take its size as a clearance on the unsafe side? The table says none.
6. **The inverse off the surface.** The factor `(a/c + c/a)/2` holds, and no reader takes a latitude as a foot. The table says which are "not reached": try to reach each one.
7. **The witness is the only way in**, it decides two margins once, on the run's band, and no later reader decides them again. Every transform keeps it, a mirror, a reversal and a scale included.
8. **At equal radii, and within the band of them, nothing divides by `a − c`** or takes its sign, and each answer is continuous with the sphere's.
9. **No other kind's answer moves.** The change touches shared code: `SurfaceKindSet` is 16 bits, `v_lever` is an `Option`, `polar_arm_inf` is new, dead code was removed. Compare before and after on an existing corpus.
10. **Each refusal is the right one**: typed, "valid, not built yet", naming the kind, and never one that calls the geometry invalid. Its standing is declared where the type has one. The new variants (`OffsetError::Spheroid`, `WallBendError::Unread`, `Door::Spheroid`, `UnsupportedSurface`) are reached.
11. **The rows can go red.** Run mutants of your own choosing, some of them on the census's silent sites.
12. **The rows that fail are main's**: the two at ε 1e-6 and the one in the slow set. Reproduce them on `3310c470c4`.

## How to work

- Build and test locally. Wrap heavy cargo commands in `local-scripts/with-build-slot.sh`. Split slow commands and run the independent parts at the same time where the machine allows it.
- Put your probes and mutants on your own report branch, named below, and never on the PR's branch. Do not comment on the PR.
- **Lane isolation.** Another review of this PR may be under way. Until your report is delivered, do not fetch, check out or read any other `ovoid/review-*` or `analysis/*` branch, nor new PR comments. If you see anything of it by accident, say so in the report.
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

Then send the session that created you (`send_message`, session_id `session_01EdpJs562v2P8w7MtXQoJxo`) a short message: the verdict, the counts, each MAJOR in one line, and the branch and commit of the report.
