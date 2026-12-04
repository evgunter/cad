# EMBEDCORNER: review of the coordinate-line-corner PR (dual review; you are one of two)

Branch `embedcorner/coordinate-line-corner`. **Frozen head and PR number are named in your
dispatch.** Base main.

- **Unit:** `work/embedcorner/a-coordinate-line-corner-of-two-lines-whose-other-is-short-is-read-by-no-corner-reading.md`.
  The row closes on the branch.
- **The other reviewer** reads the same head with this brief. You do not see each other's work.

**Read:**
- `docs/prompts/reviewer-style-lane.md` in full. It is the second half of this review, and its
  output section is owed.
- The PR body: the record.
- The diff, `git diff $(git merge-base origin/main <head>)...<head>`.
- The implementer brief, `briefs/coordinate-line-corner.md` on `origin/embedcorner/briefs`.
- The measurements on `origin/embedcorner/coordinate-line-corner-measure`.
- For the class: PR 8126's three reviews, `review/short-shared-edge*.md` on
  `origin/embedcorner/review-short-shared-edge-a` and `-b`.
  - Its MAJOR: the edge walk ran over R while the walls ran over hull(R, cell).
  - The P2 row `the-line-corners-chart-defences-are-asked-of-r-but-its-edges-are-walked-over-the-hull-of-r-and-the-cell`.

**Why this is a dual review.** A `Reading::Line` now reads a straight coordinate-line other edge,
its far end admitted and the curve leaving that end read as a wall or as a far corner. A
vertex or edge let in wrongly certifies a crossing. Every corner-reading dual review this
sitting found a MAJOR. Assume this one can be wrong in a way its rows do not see.

Falsify each claim below, by execution where you can (constructed cells, probes, mutants),
and mark it HOLDS, FALSIFIED or UNSURE with evidence.

1. **The admission is exactly what the PR states.** A lone vertex in the cell, a vertex of a
   wall other than the admitted ones, and a second edge at the straight `O`'s far end each
   refuse. Try an `O` whose far end is also V′ (a triangle of lines), and an `O` of zero
   length or below the band.
2. **One domain.** The straight `O`'s walk, the walls and the chart defences all run over
   hull_of(R, cell).
   - Build loops into the cell's part across the line, from each side and a turn away on a
     periodic chart.
   - Build a cell on a cone or sphere whose part across the line reaches an apex or pole that
     R does not. This is the P2 row's case: is it read wrongly, refused, or unreachable?
3. **`leaves_line` for a straight `O`.** `O` leaving tangent to the line, `O` at a slope of
   1e-15 to 1e-3, and `O` from its far end back toward the line. `Interval` rounding at the
   decision.
4. **The strict wall test at the line.** A one-ulp mutant on each side; a wall touching the
   line's continuation; a wall on the line between the vertex and `O`'s far end.
5. **The arm boundary with `present_chart`'s clips.** The chart reads the corner of two
   lines where no curve is in reach. Find a cell both readings claim, or that neither reads
   now but one did on main. Does the arm order change which reading a cell gets anywhere
   else?
6. **Mutants reproduce** (the PR's table). Defences given for any survivor are true, and each
   subsumed guard is disclosed in the code's doc beside it.
7. **Nothing certifies that should not.**
   - No `Crosses` body or pinned refusal moves to `Embedded` (the suite's negatives, the tour's
     three benches).
   - Each move is explained by the new reading.
   - Check the row's witnesses: torus `4v1` against cylinders `5v1`, `7v1`, `8v3`, `9v1`,
     `10v3` in `reach_split_gate_window`.
8. **CI on the frozen head.** Kernel must be red only on main's known reds:
   - the cone-legs row (`work/green/`);
   - `recourse_roster`;
   - `offer_rows`;
   - `square_search` (intermittent);
   - and, if the PR edits `self_intersection_proves_injectivity.rs`, the two inherited
     slow-set rows `a_cone_cut_out_through_its_base_…` and
     `a_nodes_corners_hold_and_its_lens_refuses`.

   Show any other red on main, or attribute it to this PR.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-coordinate-line-corner-<a|b>`, as your dispatch names it.
  Never merge it.
- Use the dev profile for heavy crates.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any
  job over 600 s `setsid`-detached and poll it in the foreground.

**Report** in at most 120 lines:
- verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- per claim;
- findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit the report as `review/coordinate-line-corner.md` and push. Do not name your model.
