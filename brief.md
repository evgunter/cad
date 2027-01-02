You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/12459 (draft), branch `ovoid/touch-second-arc`, base main.
- **Frozen head: `d4309f4aaa3016be8722768d45c7b91887296a44`.** Check it out by hash. The change is `git diff dd113ab36e..d4309f4aaa`: some 700 lines of source in `geom-brep` and `topo`, and 420 of tests.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the row `work/ovoid/a-spheroid-meets-a-plane-wherever-a-sphere-does.md`, `crates/geom-brep/src/conic_bend.rs` **first of the code**, then `curvature_arm.rs`, `curve_face/carrier_distance.rs`, topo's `bound_side.rs`, `census/point.rs`, `boolean/point_touch.rs`, `boolean/sectors.rs`, and DESIGN's `[simple.conditioned]`, `[topology.census]`, `[loud-failure]` and `[scalars]`.
- **Not findings:** what the body lists under "What is still refused" and the rows that it files; the three reds at 1e-6 that it says main has too (check one).

## What the change is

Two things. **Which side of a plane a circle or ellipse edge bends to**, where it leaves a vertex along that plane, is read by the exact rise of the edge off its tangent, where a lower bound was used. Every body with such an edge is read by it: rods, cones, cut balls. **A spheroid against a plane** now answers where a sphere does: a plane tangent to the wall off its seam, an edge that alone nicks the wall, several cuts on one face. The danger is above all **a wrong side, and so a wrong body**: a refusal is safe, a side told wrongly is not. Next: a touch told where there is a gap or a nick deeper than the band, or the reverse; a body of another kind whose answer moved; an answer at a box that a member does not have.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **The exact rise is right** (`ConicBend::of`, `conic_bend_side`). Derive it yourself before you read theirs. Your own population against an oracle of your own, in both directions of travel, from any vertex of the ellipse: slender to 1:1000, tiny and large, arcs from a hair to a whole turn and past the half turn, planes at every lean, among them one that the edge leaves, and crosses again further along. Do all readers of the answer ask only what it says (the side **at** the vertex, or the side of the whole edge)?
2. **No decided answer of main's changed, for any kind**: both trees side by side, each in its own target directory. The body says that 206 of 1,864 booleans went from a refusal to a build and none otherwise moved. Draw other bodies: cones, balls with caps, lenses, drilled and cut rods, elliptic rims on both operands, at rest and at ε 1e-6, 1e-9 and 1.37e-12.
3. **The 206 new bodies are right**, in volume, in ops that must add up and in `validate`; and the same with the long rod against a brick, a second rod, and planes 1 to 20 ε off the tangent.
4. **A tangent plane** (`census/point.rs`, `point_touch.rs`): the gap `|n·(p − o)| − √(a²n⊥² + c²n∥²)` is exact, at every ratio and lean, at the poles and the equator, across the seam; gaps and depths of 0.1 to 100 ε. `Toward::cap` claims no more than is clear of the plane.
5. **The charged radius** (`BesideSpheroid::charged_radius`) is under every radius that the charge reads, at any slope and reach. Where it is now larger than it was, is a nick or a graze read with too little charge?
6. **The departure** (`side_at`): an edge that comes back within the band is never read as off. Long edges along a needle, chords of a flat body.
7. **No wrong body** among spheroids: every op, bricks whose edge or corner alone nicks the wall, several cuts on one face and across each other's rims, tilted, far from the origin, 1:100 to 100:1.
8. **Every refusal is typed and true**, and none panics.
9. **Boxes** (`Interval`, `Dual`): each answer holds at every member.
10. **Nothing charges or pads float rounding.**
11. **The tests can go red.** Mutants of your own choosing.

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
