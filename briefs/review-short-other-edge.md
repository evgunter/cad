# EMBEDCORNER — review of PR 8062, short-other-edge (dual review: you are one of two)

PR 8062, branch `embedcorner/short-other-edge`, **frozen head
`b667d58cbb`**, base `main` (merge parent `3a83e08114`). Unit:
`work/embedcorner/a-corner-whose-other-edge-is-short-reads-no-wall-from-its-far-end.md`.
Another reviewer reads the same head with this same brief; you do not
see each other's work. Read `docs/prompts/reviewer-style-lane.md` in
full: it is the second half of this review and its output section is
owed. Read the PR body (the record), the diff
(`git diff 3a83e08114...b667d58cbb`) and the measurements on
`origin/embedcorner/short-other-edge-measure`
(`measure/short-other-edge.md`).

**Why this is a dual review.** Three corner readings (the coordinate-line
corner `corner_beside`, the plane's line corner, and the curve reading
through `graph_read`) now let into reach one more vertex — the far end
`F` of the corner's other edge `O` (`far_end`) — and the wall `W` leaving
it, each checked strictly on the read edge's face side. A vertex let in
wrongly certifies a crossing. Assume it can be wrong in a way its rows do
not see.

Falsify, by execution where you can (constructed cells, probes,
mutants), and mark each HOLDS / FALSIFIED / UNSURE with evidence:

1. **The admission is exactly `F`**: no other vertex enters reach. A
   lone vertex in the cell, the read edge `E`'s own far end, and a
   vertex of `W` other than `F` each still refuse. Try a short `O` whose
   far end is also an end of `E` (a two-edge loop), an `O` that is
   closed, an `F` that is a third corner of the same face.
2. **`W` is decided strictly on `E`'s face side over all of `R`**, per
   reading: `wall_within` (coordinate-line), `wall_told` with `y > 0`
   strictly throughout `R` (plane), `graph_beside` (curve). Try a `W`
   that leaves `F` tangent to `E`'s carrier; a `W` that dips across
   between pieces; a `W` on `y = 0`; copies a turn away on a periodic
   chart; `Interval` rounding at the strict decisions.
3. **The connectivity argument holds as built**: in `R`, the side `D`
   across `E` and `E`'s continuation past the vertex hold no boundary
   with `F` admitted, for each of the three readings. Construct the cell
   where `O` is short and `W` turns back across `E` inside `R`.
4. **The curve-reading guards** (no `F` where `O` is part of the run
   read: a conic's next arc, a run through the vertex; no `F` for a
   curved `O`; the run path's re-check without `F`). The PR reports
   mutants M6, M7, M9 red no row, and argues the wall at `F` already
   refuses in each case. Test that argument: find or build a cell where
   the guard alone stands between the reading and a false certificate
   (the PR names an analytic seam at `F` as the only such cell). If you
   build one, that is a finding either way: the guard then has a row.
5. **The mutants** the PR reports reproduce (M0–M5, M8a/b/c red;
   M6/M7/M9 surviving), and a mutant that admits `W` on the wrong side
   by one ulp, or admits `F` for every corner (not only the short other
   edge's), goes red somewhere; if not, that is a finding.
6. **Nothing certifies that should not**: no `Crosses` body or pinned
   refusal moves to `Embedded` (the embedding suite's negatives, the
   tour's three benches). The split-count drops the PR reports
   (`tiltedcut_*`, `cutaway_*`) reproduce and are explained by the new
   admission.
7. **The rows filed** carry the residue truly: (a) the short shared edge
   between two corners, (c) three readings that admit no far end, (d)
   the part past the line read by nothing (a pre-existing gap: check the
   PR's claim that the new admission stays sound there), and the
   evidence added to EMBED's margins row. The unit's row can close.
8. **CI** on the frozen head (run 47020164444): kernel red only on
   `ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation`
   (30 vs 29 at every ε; tracked under `work/green/`, inherited); app,
   lint and corrupt input green. The mesh-budget job is not gating.

Local runs: unique signal only. The suites ride the PR gate; verify the
gate's run on the frozen head (status and sha) before conditioning
anything on it.

## Mechanics

Your own cloud session; push nothing to the PR's branch. Probes may go
on your own branch, `embedcorner/review-short-other-edge-<a|b>` as your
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
Commit it as `review/short-other-edge.md` on your branch and push.
