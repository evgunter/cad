You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/11566 (draft), branch `ovoid/spheroid-measure`, stacked on PR 11524 (`ovoid/spheroid-mesh`).
- **Frozen head: `c887cc660ef7b11e1593cd6121c4ca56069e1337`.** Check it out by hash. **The change alone is `git diff dd477bda3be50920c53d965e3e2cd515d168d8c4..c887cc660ef7b11e1593cd6121c4ca56069e1337`.** The base is main with PR 11524 merged into it, on branch `ovoid/base-11566`. PR 11524 (the spheroid's triangles, and the test support that stretches a sphere's bodies) has had its own review and is not yours.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, `crates/geom-brep/README.md` where it speaks of `props`, and DESIGN's `[surfaces]`, `[sizes]`, `[scalars]` and `[loud-failure]`. The spec is `work/ovoid/a-spheroid-face-measures-its-closed-form-volume-and-area.md`.
- **Not findings:** no public door makes a spheroid body yet; STEP, sections and offsets still refuse; the filed P3 on a small face of a large spheroid.

## What the change is

A face on a spheroid (an ellipse turned about one of its axes) gets its share of a solid's volume and its area, in closed form, with a certified bound. The final check of every solid reads its volume from these numbers, and so do the public doors. The dangers: a wrong number inside a bound that says it is right; a face of a shape that the closed form does not cover, answered as though it did; the wrong side of a boundary; and a sphere's answer that moved.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **The derivation holds**: on paper, from nothing, the flux carried by the stretch (shape term and position term, anywhere and tilted), and the area as the sphere face's times the mean `m`, with `m`'s one form for long, flat and round alike.
2. **The bound is a bound.** An oracle of your own in 50 digits: random iso rectangles, whole surfaces, caps, zones, wedges, lunes, from 1:100 to 100:1, sizes 1e-3 to 1e3, up to the edge of the session box, tilted, at `f64`, `Interval`, `Dual64` and `Sym`. Is every rounding in it, the halved series' remainder included? How loose is it, on a box of radii too (the author allows a thousand times the box at `Sym`)? The author's body row lets the closed form lie outside the enclosure by 8e-14 at home and 8e-11 at 600 m, for the rounding of stored points: is that what it is, and does the same happen to a sphere?
3. **Near-equal radii** give the sphere's answer, and nothing divides by `a − c` or reads its sign. The derivative through equality is right.
4. **Only iso rectangles are admitted.** Attack `OnSphere::latitudes`: notches, steps, an L, two rims on one latitude, a face over a pole with a slit, a wedge's complement, nearly a full turn, faces cut by a plane that is nearly square to the axis, a rim off its latitude by just less and more than ε, a face whose bit says the other side.
5. **The side is right** for both senses, for a cavity, and for a bowl held from inside.
6. **What it refuses, it refuses truly**, by the kind and shape. The doubled premises on a flat spheroid (the body's second limit): what is the worst that a sound face loses?
7. **No sphere's number, bound or refusal moved**, bit for bit, nor a cone's, cylinder's or torus's. Compare with the base over a population of your own.
8. **`takes_quadrature`, `closed_surface`, `boundary_material_sign` and `seam_loops`** take a spheroid where they should, and no other reader of a surface's kind under `props` or in `topo` was missed: repeat the sweep with your own method.
9. **The tests can go red.** Mutants of your own choosing, and is the committed oracle script independent of the code?
10. **The cost** of an area at `Sym` and at `Interval` is no surprise in a document's rebuild.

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
