# EMBEDCORNER: coordinate-line-corner (implementer brief)

- **Branch:** `embedcorner/coordinate-line-corner`, from `origin/main` at `842cb9990b` or later.
  PR 8126 (short-shared-edge: `far_corner`, `corner_reach`, the line corner over
  hull_of(R, cell)) is on main.
- **Common terms:** `briefs/wave2-common.md` is binding. This branch point supersedes its base
  clause.
- **Review tier: dual (two Opus).** This is a new corner reading: a `Reading::Line` whose other
  edge is a straight coordinate line, its far end admitted. Every dual review of a corner
  reading this sitting has found a MAJOR, most recently 8126's walk-domain hole.

**Unit:** `work/embedcorner/a-coordinate-line-corner-of-two-lines-whose-other-is-short-is-read-by-no-corner-reading.md`
(P0, M). Read the whole row. Its "What a fix needs" is the sketch.
- `reading_in` gives a curved chart's coordinate-line corner `Reading::Line` only where the
  other edge is curved.
- Read a straight other edge `O` too:
  - `O` leaving the vertex into the face's side is a segment that `leaves_line` reads;
    `wall_paths` gives its path.
  - Its far end is admitted, and the curve leaving that end is a wall beside, read strictly off
    the line by `wall_past`.
  - Where that curve is in reach of R and leaves the far end, read it as `far_corner` reads the
    line's own far end.
- **First, check the arm order.** The chart's own clips (`present_chart`) read the corner of
  two lines where no curve is in reach. Your arm must not take cells that reading takes, nor
  leave a gap between them. Say which arm reads which cell, and pin the boundary with a row.

**Read first, beyond the common terms:**
- PR 8126's body and its three reviews: `review/short-shared-edge*.md` on
  `origin/embedcorner/review-short-shared-edge-a` and `-b`.
  - The MAJOR there: the edge walk ran over R while the walls ran over hull(R, cell).
  - Your edge walks, wall tests and chart defences all run over **one** domain, hull_of(R, cell).
- The P2 row `the-line-corners-chart-defences-are-asked-of-r-but-its-edges-are-walked-over-the-hull-of-r-and-the-cell`.
  - If your reading shares `rect`'s `wraps`/`chart_regular` defence, ask it of the hull.
  - Settle that row in your PR if the fix is the same line; otherwise say why not.

**Witnesses** (the row's Evidence): `reach_split_gate_window::a_cut_clear_of_the_faces_window_splits`.
- Torus `4v1` against the cylinders `5v1`, `7v1`, `8v3`, `9v1` and `10v3`, each across the
  parallel `7v1`: 16 asks.
- The cylinder's cell holds the short ruling's far end, with an ellipse leaving it.
- The harness is on `origin/embedcorner/short-shared-edge-measure` (`477e32333`). Port it into
  `embedcorner/coordinate-line-corner-measure`.

**Guards to pin**, each with a mutant and a red row:
- `leaves_line` for the straight `O`, from the vertex and from its far end;
- the strict wall test at the line, one ulp each side;
- every vertex admitted into reach, and no other;
- the one shared domain: a mutant walking `O` over R alone, and one asking the chart defences
  of R alone;
- the arm boundary with `present_chart`'s clips.

Where a guard is subsumed by another, so that no row can red it, say so in the code's doc
beside the guard (ruled this sitting), not only in the PR body.

**What must hold:**
- No census-door verdict moves from `Crosses` or a pinned refusal to `Embedded`.
- The tour's three benches still read `Crosses`.
- List every move.

**Main's known reds** are not yours. Show each on main and carry on:
- the cone-legs row (`work/green/`);
- `recourse_roster`;
- `offer_rows::every_offered_tolerance_passes_just_below_it`;
- `square_search` (intermittent);
- and, if you edit `self_intersection_proves_injectivity.rs`, the two slow-set rows routed to
  EMBEDCONE and EMBEDCHART: `a_cone_cut_out_through_its_base_…` and
  `a_nodes_corners_hold_and_its_lens_refuses`.

**If a genuine design question surfaces** (two defensible answers that change what is
certified), finish what is unambiguous and report it. Do not decide it.
