---
id: a-curve-zero-on-its-own-edge-runs-an-ulp-past-the-vertex-so-the-graph-refuses-it
kind: issue
title: A curve zero on the shared edge, not read past it, ends an ulp past V's parameter (Params::nearest moves a turn with outward rounding; Along::ending clips only at stops, which curves never list), so graph_run and under_graph refuse it
status: dispatched
opened: 2026-12-05
priority: P1
cost: E
branch: embedchart/curve-ulp-past-v
---


## Finding

Found by the square-run design pair (EMBEDCHART, 2026-12-05). Both
designers measured it independently; probes are on
`embedchart/design-square-run-A` (`TMP_U`) and
`embedchart/design-square-run-B` (`TMP_SQ_CLAMP`). Row
`a-run-turning-square-at-its-vertex-is-signed-by-no-separator`.

A face's zero curve on the shared edge `E` that is not read past it
(`past.is_none()`) is the edge's own points, so its parameters lie
within `E`'s span. But:

- `Params::nearest` moves a periodic curve's parameters by a whole turn
  with interval addition, which rounds outward. The plane's curve on `E`
  then ends one ulp past V's parameter.
- `Along::ending` clips only at `stops`, and `stops` is filled only by
  chart-line corners, never by a curve.
- `graph_run` refuses any piece that reaches past V "by however little",
  and `Along::under_graph` then refuses the curve's membership.

## Evidence

- `germ_plane_torus_frame::a_nearest_tie_in_band…` (the tie bar, 10
  asks, about 16 s): with the overrun clamped, all 3 refusals leave the
  `graph_run` exit, and the existing graph is built on them.
- On the fat corner bar, the same overrun causes most of the plane
  curve's membership failures (`under=false`). Designer A found that
  without it no choice of the graph's direction moves any of the 24.

## Fix (both designers; pick one and argue it in `Along::ending`'s doc)

- **At the source:** move a turn without widening, or fill `stops` for a
  curve at its edge's end vertices, by key.
- **At the read:** clamp in `Along::ending`, keyed on `past.is_none()`,
  to the edge's span.

Row: a curve zero ending at V by key, overshooting by an ulp, is read
within the span. Its mutant (no clamp) must go red. Also split the
measure branch's `graph_of:graph_run` stamp, which conflates the
advance check with the past-V check.
