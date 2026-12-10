# EMBEDCONE — plan

The re-measure on main is done (2026-12-08 and 09, the log). Both P0 rows and
four P1 rows closed on it. What is left at P0 and P1:

1. **The cone wall's two-arc vertex** — one unit carrying
   `a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading`
   (P1, H) and the row riding with it,
   `a-cones-section-arc-is-presented-as-a-curve-by-no-reading` (P1, M). The
   wall reads its two focal section arcs as one run through the vertex where
   the wrap edge ends, across the seam (the cone's counterpart of the
   cylinder's run of PR 8747, now `ruled_run` for both), on the focal form of `present_curved`
   (code on `embed/cone-form`). It must not rest on `one_conic`, which
   confirms the two arcs only at `f64` and only a half turn apart. Measure:
   the `CAP_CUT` bodies and the 164 census refusals at that vertex. Review: dual.
2. **The apex** —
   `the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex`
   (P1, M): 16 tests by shape. Shapes B, B′ and S are one pair, a plane
   holding both rulings through the apex, which signs neither face; A and C
   are a plane through one ruling that signs only itself. D and E are untraced.
   `a-needle-funnel-cut-at-its-apex-runs-out-of-pairs-between-a-cone-stuck-at-an-edge-and-a-plane-local-beside-the-apex`
   (P1, M) is beside the apex too, and goes to the same lane after it.

**Parked:** `two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic`
(P1, E) waits on CONIC's row on the quarter-turn statement. Item 1 is to read
past it without `one_conic`, and may answer it.

**The tail** (P2, P3): the hyperbola and parabola mint
(`a-cones-hyperbola-or-parabola-section-is-minted-as-a-projected-row-over-a-spline`),
the crossing no body pins
(`a-body-level-crossing-through-a-cone-apex-along-a-planes-second-ruling-is-unbuilt`),
and `a-small-cone-tips-apex-end-may-round-past-the-nappe-slack`.

**The measure.** `origin/embed/gate-measure` no longer merges with main; the
per-solid census door both lanes used is ported to main at `f197a4dc77`
(on `embedcone/cut-remeasure-measure`), and the apex lane's print-only door is
on `embedcone/apex-remeasure-measure`. Hosted `probe.yml` on a measure branch
runs it without a local build.
