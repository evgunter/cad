# EMBEDCORNER — review of PR 8036, tangent-pair (single FULL review)

PR 8036, branch `embedcorner/tangent-pair`, **frozen head `76814241d1`**,
base `embedcorner/reach-preamble` (`2c713e9227`, on `embed/stuck-typing`).
Unit: `work/embed/a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving.md`
on this base (on main under `work/embedcorner/`, re-scoped 2026-12-02 to
the ten pairs both presented and unparted), with its rider
`a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local`.
Read `docs/prompts/reviewer-style-lane.md` in full: it is the second half
of this review and its output section is owed. Read the PR body (the
record, with the trace table and the sweep), the diff
(`git diff origin/embedcorner/reach-preamble...origin/embedcorner/tangent-pair`)
and the lane's measure branch if one is named there.

The change, in `injective.rs`: (1) `heading` reads a zero side's
direction off the derivative across that side, not the chord to the
strip's middle; (2) `bisector` uses `t × (a + b)` where `a − b` is the
shorter vector (`a − b` loses its bisecting part below a ~1.5e-8
dihedral); (3) `graph_run` reads the other edge's advance by its sign,
keeping the direction factor, where it held the advance against the band
as a length. (1) and (2) choose a direction only; `sign_on` and `parts`
decide every side. (3) changes what is certified.

Falsify, by execution where you can, and mark each HOLDS / FALSIFIED /
UNSURE with evidence:

1. **(3) is sound.** It follows `departing`'s argument. Try to build a
   plane corner, a run through the vertex, where the other edge's
   advance is signed correctly but the graph certifies a pair that
   crosses or touches: an advance that is positive only by rounding; a
   direction factor that changes sign along the cell; an edge that
   advances then returns within the cell; `Interval` and `f64` both.
   Name the argument that makes a sign enough where a length was asked.
2. **(1) and (2) cannot certify anything wrong.** A separator's
   direction is free only if every side is still decided by `sign_on`
   and `parts`; confirm that no code path trusts the heading or
   bisector direction beyond choosing the plane (no early accept, no
   skipped sign). Mutants that perturb the chosen direction (a random
   tilt, the old chord) certify nothing new that is false.
3. **The mutants** the PR reports reproduce and go red for their stated
   reasons; add any that should and do not.
4. **Nothing certifies that should not**: no `Crosses` body or pinned
   refusal moves to `Embedded` (the suite's negatives, the tour's three
   benches); the census-door moves and the tour lines the PR reports
   reproduce. The removed 1e-12 seam-fold pin: its row is right to
   close (the body holds, not merely stops refusing).
5. **The trace's three causes** are what the witnesses show; the sliver
   row is EMBEDCHART's and not this unit's to fix; the rider's trace
   (two corners sharing a ray) is right and the rider is right to stay
   open.
6. **The rows**: the body rows ask the program's poses at both scalars
   or pin a named exit (`program.md` on main); the pocket's 52 s is in
   the slow set.
7. **CI** on the frozen head: kernel, app, corrupt input green; `lint`
   red only on the inherited `bit-identity-consumer.sh`. The mesh-budget
   job is not gating; do not wait on it.

Local runs: unique signal only. The suites ride the PR gate; verify the
gate's run on the frozen head (status and sha) before conditioning
anything on it.

## Mechanics

Your own cloud session; push nothing to the PR's branch. Probes may go
on branch `embedcorner/review-tangent-pair` (never merged). Release
builds of `sweep`'s and `editor-core`'s `all` crates OOM in such a
container: dev profile there, or one crate at a time with `-j 1`.
Foreground rule: never end your turn while a build or test of yours is
unfinished; a job over 600 s goes `setsid`-detached with its PID
recorded and is polled in the foreground.

## Report

≤150 lines: verdict (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS ·
REJECT); per claim HOLDS / FALSIFIED / UNSURE with evidence; MAJOR /
MINOR / NOTE, each MAJOR marked DEMONSTRATED or BY-INSPECTION; then the
`## Style` section. Name what you executed. Do not name your model.
Commit it as `review/tangent-pair.md` on your branch and push.
