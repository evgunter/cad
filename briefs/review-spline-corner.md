# Review: `embedcorner/spline-corner`, PR 11539

Common terms: `briefs/review-duet-common-1226.md` (binding). Implementer brief: `briefs/spline-corner.md`.
Row: P0 `work/embedcorner/a-corner-of-two-spline-edges-square-to-the-chart-is-read-by-no-run.md`.
**Frozen head: `8a10c2c1782abbd4563427696ffdc99470911c4e`** (the lane's head `82ae19ff04` with main merged in by the
orchestrator: the only conflict was `.config/nextest.toml`'s slow-set block). Report branch:
`embedcorner/review-spline-corner`, report file `review/spline-corner.md`.

Claims to falsify:
1. `graph_read`'s new fold-back past a curved next edge `O` reads only where the curve stops at the vertex, the
   vertex is shared by the curve alone, no wall is beside, the curve is not read from both ends, the pair is not one
   run, and the chart has no periodic axis; everywhere else the arm chosen is main's.
2. Every piece of `O` that meets `R` is decided onto the face's side by the height rate `η′`, with `η` zero at the
   vertex, so `O` lies strictly on the face's side of the curve's graph wherever it is in `R`.
3. `reach` (the farthest column bound, the way onward, of every piece read onto the face's side, seeded with `O`'s
   start) bounds every point of `O` in `R`, so clipping `R` at `min(reach, R's side)` loses no point of the face.
4. The part of `R` past the clip holds no point of the face: it is connected, meets no boundary of the face, and
   beside the vertex lies outside the face's sector.
5. The strip from the vertex's column out to `reach` lies within the band of the vertex as `on_vertex` metres it by
   the partials over `R`, so the concession is no wider than the straight fold-back's.
6. A reflex square corner of two splines is not folded back; a curve bowed back across the vertex's column is read
   correctly whichever way along the columns it runs.
7. A cell that `curve_onward` presented is unchanged; `present_corner`, `present_plane`, `beside_curve` and every
   separator are unchanged.
8. No verdict of `sweep::all a_square_cornered_loft_is_read_at_its_corners` moves from `Crosses` to `Embedded`;
   the bite still refuses `Departure`, filed on EMBEDSMOOTH's row; the PR's mutant table holds as stated, with the
   "no wall beside" guard a defence that no row reds.
9. The P0 row's table was stale on main `c10d6c7bd07`: five of its six bodies were `Embedded` and both drafts built
   before this change.
