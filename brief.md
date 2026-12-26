You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/11690 (draft), branch `ovoid/spheroid-kind`, stacked on PR 11541 (`ovoid/revolve-spheroid`).
- **Frozen head: `a492b6c983a4911d1632eca4b3c01f56909f59c7`.** Check it out by hash. **The change alone is `git diff e5b14b1a2b1f873cc24f38fb195f856fd7d8c38e..a492b6c983a4911d1632eca4b3c01f56909f59c7`.** The base is PR 11541 with PR 11566 merged into it, on branch `ovoid/base-readers`. Both have had their own reviews and are not yours; nor is PR 10614 (profiles with ellipse arcs) below them.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the module docs of what changed (`crates/topo/src/spheroid_region.rs`, `crates/geom-brep/src/implicit.rs`, `crates/geom/src/cover/carrier.rs`), and DESIGN's `[surfaces]`, `[simple.conditioned]`, `[topology.census]`, `[scalars]`, `[intrinsic.contingent]` and `[loud-failure]`. The spec is `work/ovoid/a-spheroid-face-is-read-by-every-reader-at-rest.md`.
- **Not findings:** a plane cutting a spheroid, sections, offsets, blends and a ray's crossing still refuse; an edge aslant on a spheroid (neither a parallel nor a meridian) refuses; the branch conflicts with main, and that merge is made after this review.

## What the change is

Until this change a solid with a face on a spheroid (an ellipse turned about one of its axes) could be built but never passed the final check (tier 3), because every reader refused the surface by its kind. Now each reader that the check asks takes it: which side of an edge a face lies on, whether a point is in a face, whether two faces touch, how curved the surface is, whether an edge lies on it, whether the face crosses itself. Most of them read a spheroid as a sphere that has been stretched or shrunk along its axis. That is exact for what a stretch preserves and wrong for lengths and angles. The dangers: a length or an angle read on the image and used as though it were the body's; a bound from the wrong side; an unsound body that is now accepted; and a sphere's, cone's, cylinder's or torus's answer that moved.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **No unsound body with a spheroid face passes.** Build them: a bowl whose inner wall comes through its outer one by 2ε to 100ε; an edge moved 1.5ε to 20ε off its spheroid, in and out, at the pole, the equator and between; a face with its sense flipped; a cavity that breaks out; two shells that touch or cross on the axis; a wedge folded on itself; a zone whose rims are exchanged. At long, flat and nearly round shapes, 1:100 to 100:1.
2. **The sound ones all pass**, at every scalar where the sphere's body does (`f64`, `Interval`, `Dual64`, `Sym`), at ε of 1e-6, 1e-9 and 1.37e-12: full, wedges, zones, bowls, a spheroid between cones, small and large, tilted, 990 m off. Where a sound one refuses, does the sphere's twin refuse too, and does the refusal say what is true?
3. **The shrink onto the lesser sphere** (`spheroid_region.rs`): the map draws no two points apart, sends each boundary edge to a circle at the same parameter, and keeps sides. So no margin read on an image exceeds the body's. Prove it or break it, for both long and flat, and for an edge's end, a tangent, a direction and a normal, which a stretch does not carry like points. How much room is lost, at 100:1, between a face's edges and a point that the reader then refuses?
4. **The distance to the surface is bounded on both sides** (`implicit.rs`, `geom::cover::off_spheroid`): never above the true distance where a clearance is read, never below it where an incidence is. Use an oracle of your own at 50 digits: near the surface, far from it, at the centre, on the axis inside the evolute, at the poles and equator, both shapes, sizes 1e-3 to 1e3, and over boxes. The author says that it is exact to first order on both sides: is it, at 100:1 at the pole, for a distance that is not small beside the least radius of curvature?
5. **The curvature reading** (`curvature_arm.rs`, `dihedral.rs`): both principal radii against your own derivation, their use as a lever, and every reader whose docs say that `|∇F| − 1` is an elevation, which on a spheroid it is not. Is there one left that uses it so?
6. **The chart** (`pcurve_cache.rs`, `projected.rs`, `chart_region.rs`): latitude and azimuth on the squashed sphere, with the margins read on the spheroid's own lengths. Is each margin on the right one? The seam, a pole on an edge, a face around a pole, nearly a whole turn.
7. **`unprojected` refuses all and only the aslant edges.** Find an edge that is neither a parallel nor a meridian and is read as one, and a parallel or meridian that is refused.
8. **The census and the clearance** answer for spheroid × each other kind as they answer for the sphere's twin, or refuse as unbuilt. No pair is answered by a formula that holds only for a sphere. Repeat the sweep of readers of a surface's kind in `geom-brep`, `topo`, `sweep` and `mesh` with your own method.
9. **No other kind's answer, margin or refusal moved**, bit for bit, except those that the PR names. Compare with the base over a population of your own.
10. **The tests can go red.** Mutants of your own choosing. Two files of refusals were removed: is everything they still had to say held elsewhere?
11. **The cost** of the final check on a body with a spheroid face, beside the sphere's twin, at each scalar.

## How to work

- Build and test locally. Wrap heavy cargo commands in `local-scripts/with-build-slot.sh`. Split slow commands and run the independent parts at the same time where the machine allows it.
- Put your probes and mutants on your own report branch, named below, and never on the PR's branch. Do not comment on the PR.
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

Then send the session that created you (`send_message`, session_id `session_01EdpJs562v2P8w7MtXQoJxo`) a short message: the verdict, the counts, each MAJOR in one line, and the branch and commit of the report.
