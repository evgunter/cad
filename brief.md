You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/11524 (draft), branch `ovoid/spheroid-mesh`, on main.
- **Frozen head: `6b663ccc2952a5558145f34fb0e195100b584f0a`.** Check it out by hash. The change is `git diff origin/main...6b663ccc29`.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, `crates/mesh/README.md` (above all `[mesh.sizing]`), DESIGN's `[surfaces]`, `[sizes]` and `[loud-failure]`. The spec is `work/ovoid/a-spheroid-face-tessellates-within-its-own-sizing-theorem.md`. The kind itself landed with PR 10328.
- **Not findings:** no public door makes a spheroid body yet (the revolve is a unit of its own); volume, STEP, sections and offsets still refuse; the ellipse edge's loose chord is filed for TESSLANE.

## What the change is

A face on a spheroid (an ellipse turned about one of its axes, stretched or flattened) can be drawn as triangles. The step sizes come from a theorem of its own, as coarse as the theorem allows, with no safety factor. **The review is above all of the proof.** The dangers: a triangle farther from the surface than was asked, without a word; a mesh with a crack; a bound that is true but not the one that the code computes; and steps finer than need be.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **The proof holds, step by step.** Check it on paper from nothing: that a triangle with corners on a convex surface is no farther from it than from one tangent plane, and in which direction "deviation" is then measured (mesh to surface, surface to mesh, or both; does the README's promise ask for both?); that the bound of a cell is right for either way of cutting its diagonal, for a fan at a pole, and for the triangles that the trimmed lane makes, whose corners are not a cell's; that `δ/s` is concave in cos²v for prolate and oblate alike, so that two ends suffice; and that the pair of largest `P·Q` is what the code finds.
2. **What the code computes is what the proof says**, rounding included: at δ from 1e-9 of the size to larger than the body, windows that touch a pole, hold both poles, hold the equator, or are very thin, and steps that are capped by a turn or by the chart.
3. **No triangle stands farther off than δ.** An oracle of your own for the distance to a spheroid, on random faces: ratios to 100:1 each way, sizes 1e-3 to 1e3, far from the origin, tilted, trims by circles of latitude, meridians, tilted planes' curves if the lane admits them, holes, a face over a pole, one that crosses the seam.
4. **It is as coarse as it can be.** Is there a pair of steps on the same grid with fewer triangles within δ? The README says how a lane's looseness is to be stated: is what is lost at a pole, or by rows uniform in latitude, said there?
5. **`cert_spheroid` never understates**, for any triangle that the lane can hand it, thin and large ones too, and is what `check_mesh` and the volume's bound rest on.
6. **The mesh is watertight** beside every neighbour that a sphere's face can have, and where two spheroid faces share an edge. The join's split point is on the surface, and between its neighbours.
7. **The sphere is untouched**: `latitude_heights` and `sphere_sag` are shared now. No sphere's mesh, count or golden moves, bit for bit.
8. **Every radius is read as two**: nothing divides by `a − c` or reads its sign, and near-equal radii behave as equal ones.
9. **No site was missed.** Repeat the author's sweep with your own method over `mesh`, and whoever consumes a mesh (viewer, STL, measure, demos, Python): a wildcard arm, a `matches!`, a helper that answers for a kind, memo keys.
10. **The tests can go red.** Mutants of your own choosing, in the steps, the window, the certificate, the join and the memo.
11. **The test support** (`stretched_along`, `restate_on`, `tessellate_impl` on a `&Body`) opens no door to production, and the bodies that it makes are what they say.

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
