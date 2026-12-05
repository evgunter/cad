# EMBEDCHART — review: curve-ulp-past-v (a curve read alone through a corner stops at V)

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8348, branch `embedchart/curve-ulp-past-v`.
- **Frozen head**: `44ef7393a`. gate ok is green.
- **Implementer brief**: `briefs/fix-curve-ulp-past-v.md`.
- **Rows**:
  - `a-curve-zero-on-its-own-edge-runs-an-ulp-past-the-vertex-so-the-graph-refuses-it` (the unit).
  - Filed by the PR: `a-cell-past-a-vertex-only-by-the-faces-own-box-reads-the-curve-continued` (design question).
  - Filed by the PR: `a-zero-read-alone-through-a-corner-on-a-wall-or-chart-line-records-no-stop-at-the-vertex`.
  - Filed by the PR: embedcorner `a-plane-corners-side-read-through-a-vertex-records-no-stop-at-it`.
- **Measurement branch**: `embedchart/curve-ulp-past-v-measure`.
- **Probe branch**: `embedchart/curve-ulp-past-v-review`.
- **Review tier: single.**

## The change, as reported

- **Trace**: the overrun is not in `Params::nearest`.
  - A plane curve read ALONE through a non-conic corner is continued past V by `graph_read`'s `GraphRun::Alone` arm.
  - `narrowed` then brackets t 2 ulps past t_V.
  - `ending()` widens the piece by 4.4e-16, so `graph_run` refuses past<=0.
- **Fix**:
  - `graph_read` records `Graph::stops` when the corner is not a conic AND the column end on t's side is EXACTLY V's reading.
  - `present_curved` turns that into `Along::stops=[V]`, and `ending` cuts there.
  - There is no ε: the test is exact equality.
- **Rejected alternative**: the square-run designers' read-side clamp, keyed on `past.is_none()`. The implementer argues it is unsound for two reasons:
  - Where the cell reaches past V's column, the continued curve lies in R, and sign_on needs ψ=0 on it.
  - It would also catch the `OnShared::Both` conic, whose params past V belong to the other shared edge.
- **Measured**:
  - Tie bar: 7/3 → 7/3. One ask moves from past-v to graph_of:unsigned, and two stay at past-v. Their column end is the face's own outward-rounded box, 7e-16 past V's reading. That is filed as the design question.
  - Fat bar: 185/80, identical.
  - Tour walk: identical.
  - The graph_of:graph_run stamp is split into past-v and advance.
- **Mutants**: two are run.
  - "No stop recorded" goes red.
  - "Stop recorded without the column-end check" (over-certify) goes red.
  - No row covers dropping `!th.conic`.

## Claims to falsify

1. **The stop is sound.** Cutting at V when the column end is exactly V's reading must never drop zero points that lie in R.
   - Find a case where the column end equals V's reading but R still holds points of the continued curve past V. Consider f64 versus Interval, a turned copy, and V's reading with width.
   - Is "exactly V's reading" checked against the same enclosure that R's side was built from?
2. **`!th.conic` is load-bearing.** With no row covering it, construct or argue the case where dropping it would cut the Both-conic wrongly. If it can be pinned cheaply, ask for a row.
3. **The argument against the past.is_none() clamp is right.** This matters beyond the PR: the next unit, square-to-both `t` (row `a-run-turning-square-at-its-vertex-is-signed-by-no-separator`), was measured at 191/265 under that clamp. A designer is measuring it separately on this head. Judge the argument on its merits: is a past-None curve zero continued past V by GraphRun::Alone really zero points in R?
4. **The sweep and the filed rows are honest.** The present_wall, present_line_corner and present_plane_corner hits are filed, not fixed. Is any of them reachable on a census ask today, and so a P1 rather than a P2/P3?
5. **Style and docs**: review-common items. The changed docs are `stops`, `ending`, `under_graph`, `graph_run` and `Graph::stops`. `Along::stops` now carries a second meaning; check that its doc says so.
