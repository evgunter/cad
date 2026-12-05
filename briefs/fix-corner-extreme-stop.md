# EMBEDCHART: implementer brief for the corner-extreme stop

- **Branch**: `embedchart/corner-extreme-stop`, from main `1f16e4f7a6e2472da108bfaea61d60284e14b9d4`.
- **Review tier: dual.** This is a soundness unit.
- **Row**: `work/embedchart/a-cell-past-a-vertex-only-by-the-faces-own-box-reads-the-curve-continued.md` (P2). Read its `## Design` section.
- **Spec**: the "## Design revised" section of `work/embedchart/a-run-turning-square-at-its-vertex-is-signed-by-no-separator.md`. The spec binds. Read all of it.
- **Also answers**: `work/embedchart/a-zero-read-alone-through-a-corner-on-a-wall-or-chart-line-records-no-stop-at-the-vertex.md`, for walls.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.

Then read the designers' probes:
- `origin/embedchart/design-face-box-B` @ 9aa889b0e: `TMP_FB` (the predicate) and `TMP_FBV` (its counts). This is the reference form.
- `origin/embedchart/design-square-run-A`: `TMP_G3` (square-to-both `t`, which is NOT in this unit) and `TMP_WB` (the exact-reading stop in `present_wall`). The face-box-B branch is built on it.

## Context

PR 8348 (merged) records `Graph::ends_at` (→ `Along::stops`). It does so in `graph_read`'s `GraphRun::Alone` arm, and only where the column end on t's side is EXACTLY V's chart reading.

This unit widens where the stop is recorded, in `graph_read` and in `present_wall`, by a structural fact: V's corner is the face's extreme on the column axis within R.

## The fix

Record the stop at V on the column end on t's side (the side the curve runs past V) when all four hold:
- **(a)** V's other edge leaves V either exactly along the column's coordinate line, or certified away from the strip. "Exactly along" means:
  - off a plane: its stored pcurve is an iso holding the column axis;
  - on a plane: its 3D direction · the column's reference vector is exactly 0 (an exact interval zero).
- **(b)** The curve leaves V certified away from the strip (the sign of its chart rate).
- **(c)** The corner is convex: the curve's leaving direction lies on the other edge's face side, certified (`toward_face` / `face_side`).
- **(d)** Every other edge in reach of R reads certified off the strip, at or beyond V's reading.
  - Read (d) over R **as widened to V's reading**, not over `piece.local` (the cell's ball). `present_wall` already rebuilds `Local::of(chart_ball(x, a))` for its widened R; reuse it. In `graph_read`, decide the stop after its R is built, against that same `Local`.
  - This also closes the same gap in PR 8348's exact-reading rule. Apply (d) to that rule too, so the exact-reading stop is not recorded while an edge of the widened R reaches the strip. Measure what that costs. Expected: nothing.

**Why it is sound.** No boundary in R passes c, V's exact column value. So R's part past c lies entirely inside the face or entirely outside it. It borders V on the other edge's non-face side, so it lies entirely outside, at any width. Trimming the zero there drops no face point. This is the same certificate as `sides_are_the_faces`' convex corner.
- It adds no ε concession and needs no tolerance.
- Say this in the docs of `Along::stops`/`ending` and at the recorders.
- If you find a case where (a)–(d) hold and the strip still holds a face point, STOP and report it.

**Not in this unit:**
- Square-to-both `t`: that is the next unit.
- A curved other edge, i.e. a generalization of (a). There were 930 such cases on the fat bar, and none changes a verdict.

## Rows

- **Unit rows, in both readers** (`graph_read` and `present_wall`):
  - **Stopped**: a column end past V's reading by 1 ulp and by 0.1, with (a)–(d) holding.
  - **Not stopped**, one row each:
    - a reflex corner (fails c);
    - the other edge leaving into the strip (fails a);
    - a far edge whose reading reaches the strip, including one that is in the widened R but outside `piece.local` (fails d);
    - a plane line whose direction is not exactly on the column line.
  - Run a mutant per condition (drop a, b, c, d in turn) and report each red.
- **Census, expected unchanged**:
  - the fat corner bar (census door; see the design-square-run-A / torus-wedge-measure branches for how it is run): 185/80;
  - the tie bar `germ_plane_torus_frame::a_nearest_tie_in_band…`: 7/3.
  - Report ask by ask that no verdict moves. Also report the exit-stamp counts (`graph_run:past-v`, `graph_run:advance`, `graph_of:unsigned`) before and after, to show the stop takes past-v exits away.
- **Square-to-both on top, as a measurement only** (port TMP_G3 to a measure branch; do not merge it):
  - confirm the fat bar gives 191/74 and the tie bar 10/0;
  - list the 6 and the 3 asks. The next unit needs them.
- **Tour walk**: identical.

## Report

Report via send_message to "@parent" with:
- the PR number and head;
- the gate result;
- the measurements above;
- the mutant table;
- the sweep (§5): every other recorder of a vertex stop, i.e. `present_chart`'s sides, `present_plane_corner` (the embedcorner P3 row) and `present_line_corner`. Does the corner-extreme rule apply to each? Apply it if small; otherwise file.
