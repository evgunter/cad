You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/11774 (draft), branch `ovoid/spheroid-measure`, base main.
- **Frozen head: `68ea8f08d981ae4a1096374ec980068fd9fd9e9f`.** Check it out by hash. **The change alone is `git diff 08faec627991342afd9c670e70d8cdb1320fc838..68ea8f08d981ae4a1096374ec980068fd9fd9e9f`**, some 1,000 lines of source and as many of tests.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the module docs of `crates/geom-brep/src/props/curved/spheroid.rs`, `props/curved/spheroid/aslant.rs`, `props/quad/spheroid_rim.rs` and `props/quad/series.rs`, and DESIGN's `[simple.conditioned]`, `[scalars]`, `[intrinsic.contingent]` and `[loud-failure]`, with what the certification pages say of a certified integral. The spec is `work/ovoid/a-spheroid-face-measures-with-any-loops.md`.
- **Not findings:** a dual scalar refuses an edge aslant (neither a parallel nor a meridian), typed and filed; the final check does not take such a face yet; no operation cuts a spheroid yet; the branch is behind main.

## What the change is

A spheroid is an ellipse turned about one of its axes. Until now the kernel could measure the volume under and the area of a face on one only where the face is a rectangle of latitude and azimuth. Now it takes any loops, holes included, whose edges are plane sections. Volume is the stretched sphere's. Area is a sum over the edges of one integral, in closed form for parallels and meridians and by a certified quadrature for the rest: Taylor jets on panels, halved until they settle. A measure states an enclosure or an error, and callers rely on the true value being inside it. The dangers: an enclosure that does not hold the truth; an error that is hidden where the geometry is off by part of ε; a face whose loops are read with the wrong sense or winding; a value for a face that should have refused; and a rectangle's, sphere's or other surface's measure that moved.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **The formula.** `area = a²·(M·(unit sphere face's area) − Σ ∫ (W(s) − M·s) dφ)`: derive it yourself, for long and flat, with a loop around a pole, around both, through a pole, across the seam, a face that is nearly the whole spheroid, and holes. Is the sphere face's area right for every such face (which side of the loop, a multiple of 4π)?
2. **Every enclosure holds the truth**, at `f64` where one is stated, and at `Interval`. Use an oracle of your own that reads no edge, at 30 digits or more, over random plane sections, at ratios from 1:100 to 100:1, near the poles, tangent to a meridian or a parallel, small beside the spheroid, and far from the origin.
3. **The Taylor rule's remainder is a proved one**: the last jet enclosed over the whole panel, the recurrences right, division by zero impossible, also at `s` near ±1 and at `κ` near 1. No part of it estimates or pads float rounding, or rests on a rounding of `f64` that no enclosure carries.
4. **An edge within ε of a plane section, or off the spheroid by part of ε, states what that moves the area and the volume by** (`Stretch::slack`, constants `4·|κ − 1| + max(1, κ)`, arm `2a`). Derive the bound. Is it one at 100:1, at the pole, for a short edge and a whole one? The body says that an `f64` closed form "states no bound, so it does not change": is that so for the caller, and is it what the sphere does?
5. **Method and never meaning**: an edge in the band between a meridian or parallel and aslant gives the same value either way, and none refuses for being in the band. And what is no plane section, or lies off the surface, refuses.
6. **The volume** under a face with an edge aslant, holes and a far origin.
7. **Boxed inputs** (`Interval` radii, frame, edge ends): the enclosure holds every member's value.
8. **Refusal and cost**: is there a sound face that runs into the cap of 1024 panels, or takes a second? What does a user see?
9. **The loosened test** (`a_round_spheroid_reads_as_its_sphere`, 6 times the sphere's width where it was 4) is loosened for the reason given and no more.
10. **No rectangle's, sphere's, cone's, cylinder's or torus's measure moved**, except as the body names. Compare with the base.
11. **The tests can go red.** Mutants of your own choosing, in the formula, the remainder, the slack and the choice of method. The new oracle script agrees with yours.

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
