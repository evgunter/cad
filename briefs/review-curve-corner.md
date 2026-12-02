# EMBEDCORNER — review of PR 8028, curve-corner (dual review: you are one of two)

PR 8028, branch `embedcorner/curve-corner`, **frozen head `8fd9ded998`**,
base `embedcorner/reach-preamble` (`2c713e9227`, on `embed/stuck-typing`).
Unit: `work/embed/a-corner-of-two-curves-is-read-as-no-run.md` on this
base (on main it is `work/embedcorner/…`); its body is the spec, its
"Acceptance, scope and what the build must hold" section above all.
Another reviewer reads the same head with this same brief; you do not
see each other's work. Read `docs/prompts/reviewer-style-lane.md` in
full: it is the second half of this review and its output section is
owed. Read the PR body, the diff
(`git diff origin/embedcorner/reach-preamble...origin/embedcorner/curve-corner`)
and the lane's measurements on `origin/embedcorner/curve-corner-measure`
(`measure/curve-corner.md`).

**Why this is a dual review.** The first reading of a curved next edge
(PR 7320's `curve_onward` ladder) was unsound — a next edge that turned
and came back through the columns inside `R` was presented by one side —
and no suite row caught it until review. This unit reads the same corner
again. Assume it can be wrong in a way the PR's rows do not see.

Falsify, by execution where you can (constructed corners, probes,
mutants), and mark each HOLDS / FALSIFIED / UNSURE with evidence:

1. **Sound.** `curve_onward` cuts the next edge's chart curve over its
   whole span into runs over the columns; the run at the vertex must
   advance away from it on every piece and pass the columns' far end;
   every other run is held `apart` from the final `R`. So the next
   edge's points in `R` are exactly that run's. Try to break it: a next
   edge that comes back into `R` tangent to a column line, at a column's
   end, inside one piece's enclosure, or by a run that `runs` does not
   cut as a run; a vertex run that leaves `R` across the other axis
   before the far end; the reach "taken up to the first parameter
   decided past that end" being too short; a next edge that is a conic
   arc nearly closing; an ellipse; `Interval` rounding at each decision.
2. **`lies_back` / `away_product`.** `continues` and `lies_back` now share
   `away_product`: `continues` reads exactly as before on every input,
   and `lies_back` refuses exactly an arc of the first curve's conic
   lying back over it.
3. **The scope guards**: a periodic chart is refused (`Structural` at the
   unread-corner arm, pinned); `graph_run` refusing a closed next edge
   loses no corner `corner_of` can make.
4. **Acceptance**, item by item as the row lists it, reproduces on the
   head; the removed-`apart` mutant goes red on
   `a_curved_next_edge_that_comes_back_into_r` for the stated reason;
   and a mutant that drops the monotone-advance test, or the "passes
   the far end" test, goes red somewhere. If one survives, that is a
   finding.
5. **Nothing certifies that should not**: no `Crosses` body or pinned
   refusal moves to `Embedded` (the census door, the suite's negatives,
   the tour's three benches); the census and tour moves the PR reports
   reproduce.
6. **The barrel's `Interval` exit** (two side walls across their tangent
   seam, cylinder × cylinder) is truly the other row's
   (`three-fillet-bodies-embedded-at-f64-refuse-at-interval-on-pairs-untraced`),
   not a consequence of this reading.
7. **The rows** ask the program's poses at both scalars or pin a named
   exit (`program.md` on main); the slow-set row's 84 s is in the slow
   set, not the fast set.
8. **CI** on the frozen head (run 46907032345): kernel, app, corrupt
   input green; `lint` red only on the inherited `bit-identity-consumer.sh`.
   The mesh-budget job is not gating; do not wait on it.

Local runs: unique signal only — your constructions, probes, mutants.
The suites ride the PR gate; verify the gate's run on the frozen head
(status and sha) before conditioning anything on it.

## Mechanics

Your own cloud session; push nothing to the PR's branch. Probes may go
on your own branch, `embedcorner/review-curve-corner-<a|b>` as your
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
Commit it as `review/curve-corner.md` on your branch and push.
