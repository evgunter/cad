# EMBEDCORNER — review of PR 8029, converging-walls (dual review: you are one of two)

PR 8029, branch `embedcorner/converging-walls`, **frozen head
`08983c05b2`**, base `embedcorner/reach-preamble` (`2c713e9227`, on
`embed/stuck-typing`). Unit: `work/embed/a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes.md`
on this base (on main under `work/embedcorner/`). Another reviewer reads
the same head with this same brief; you do not see each other's work.
Read `docs/prompts/reviewer-style-lane.md` in full: it is the second half
of this review and its output section is owed. Read the PR body (the
record), the diff
(`git diff origin/embedcorner/reach-preamble...origin/embedcorner/converging-walls`)
and the measurements on `origin/embedcorner/converging-walls-measure`.

**Why this is a dual review.** Three new presentations, each dropping a
region across a read edge and admitting a wall beside it, and a change
to `graph_read`'s step 2 that every curve reading shares (`alone` →
`beside_of` + `graph_beside`). A wrong admission certifies a crossing.
Assume it can be wrong in a way its rows do not see.

Falsify, by execution where you can (constructed cells, probes,
mutants), and mark each HOLDS / FALSIFIED / UNSURE with evidence:

1. **`beside_line` is sound**: the line is presented as if the curve
   were not in reach, and kept only where every point of the curve in
   the cell lies in `R`, strictly inside each side of `R` inside the
   cell (`wall_within`: pieces halved, each enclosed by its image and by
   the mean-value form about its middle, on every copy by whole turns).
   Try: a curve that dips across the line between samples; a curve
   tangent to `R`'s inner side; a copy a turn away on a periodic chart;
   `Interval` rounding at `wall_within`'s decisions.
2. **`graph_beside` is sound**: every other wall in `R`'s reach decided
   strictly on the face's side of the graph, column by column, on the
   sheared axis `ℓ = b − m·a`. Try: a wall that crosses the graph within
   a column; a wall whose ends lie in `R`; a slope `m` far from the
   run's slope elsewhere in the column range; a vertical-ish run; two
   walls converging tangentially (slowly) — the PR says no angle is
   read, check that the shear does not hide a crossing.
3. **The three-wall corner** (`corner_beside`, and the curve corner
   through 2): the third wall's ends out of reach, no vertex admitted
   but the corner's; a third wall that meets the corner's other edge
   inside `R`.
4. **The connectivity argument** for the dropped region `D` (a convex
   box across a line; every column reaching `R`'s far side across a
   graph) holds for each presentation as built, not only as argued.
5. **The change to step 2 is shared by every curve reading**: no curve
   reading that refused before now presents something wrong. Name what
   you ran.
6. **The mutants** the PR reports reproduce, and a mutant that admits a
   wall on the wrong side by one ulp, or skips the copies in
   `wall_within`, goes red somewhere; if not, that is a finding.
7. **Nothing certifies that should not**: no `Crosses` body or pinned
   refusal moves to `Embedded` (the suite's negatives, the tour's three
   benches); the gate and tour moves the PR reports reproduce; the two
   re-pins (`an_edge_in_reach_of_the_widened_corner_refuses`, the tilted
   slab's corner count) are right, not weakened.
8. **The three rows filed** carry the residue truly and the unit's row
   can close; the body row asks what the program requires (`program.md`
   on main) or says why not (`f64` only: the booleans build at the point
   scalar).
9. **CI** on the frozen head: kernel and app; `lint` red only on the
   inherited `bit-identity-consumer.sh`; `corrupt input` red only on
   CHARTTAIL's torn-body seeds, which replay on the base. The mesh-budget
   job is not gating; do not wait on it.

Local runs: unique signal only. The suites ride the PR gate; verify the
gate's run on the frozen head (status and sha) before conditioning
anything on it.

## Mechanics

Your own cloud session; push nothing to the PR's branch. Probes may go
on your own branch, `embedcorner/review-converging-walls-<a|b>` as your
dispatch names (never merged). Release builds of `sweep`'s and
`editor-core`'s `all` crates OOM in such a container: dev profile there,
or one crate at a time with `-j 1`. Foreground rule: never end your turn
while a build or test of yours is unfinished; a job over 600 s goes
`setsid`-detached with its PID recorded and is polled in the foreground.

## Report

≤150 lines: verdict (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS ·
REJECT); per claim HOLDS / FALSIFIED / UNSURE with evidence; MAJOR /
MINOR / NOTE, each MAJOR marked DEMONSTRATED or BY-INSPECTION; then the
`## Style` section. Name what you executed. Do not name your model.
Commit it as `review/converging-walls.md` on your branch and push.
