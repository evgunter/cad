---
id: which-side-or-pole-a-face-holds-has-several-readers
kind: issue
title: Which side of its loop, or which pole, a face holds has several readers, and the chart window folds latitudes twice
status: open
opened: 2026-12-23
priority: P3
cost: H
---

Found by the reviews of PR 10081 (`boxes/one-chart-window`).

**What.** Each of these answers which side of its boundary a face lies on,
or which pole or apex of its chart it holds, by its own reading:

- `topo::cover`'s `is_bounded_side` and `poles_held`: the loops' turns and
  their signed chart area (`stretches::area_sense`), at no band;
- `topo::clearance`'s `winds_nowhere`: whether a cone face's boundary
  winds, for whether it may hold the apex;
- `topo::cover`'s `cone_hull_may_miss_apex`: the same question, off the
  lift decided at the band;
- `topo::pcurves::decision`'s `face_above`: the side of a joint on a
  chart's singular set;
- `geom_brep::props::curved`'s `sphere_loop_side` and `pole_side`: the side
  the mass properties integrate over.
- `topo::spline_trim`'s `chart_side`, off `area_terms`: a spline face's
  signed chart area as chords, each curved piece bounded by its control
  box, cut until the ladder decides, with a strip form
  (`AreaForm::Strip`) for loops that wind. It is `area_sense`'s
  construction on another record, with a bound, a budget and a strip form
  of its own;
- `topo::chart_region`'s `loop_measures`, read by `ScaledFace::build`'s
  `orient`: a chart polygon's shoelace over its perimeter, at the band;
- `topo::loop_winding`: a planar loop's area over its perimeter, at the
  band, and the ladder `chart_side` decides by.

They read different records (the stored lift, a lift decided at the band,
the 3D edges, a chart polygon, a net) at different layers, so they may not all be one question.

**Beside it, in the window itself:**

- `cover::latitude_window` folds its loops' latitudes in a loop of its own
  beside `PeriodicChartWindow::step`, which keeps the coordinate lines too.
- `PeriodicChartWindow::open_loop` abandons a second loop, and only test
  rows hand it one: `bounded_chart_window` hands the outer loop.

**Done when** each reader is folded into one reading or its question is
stated as its own at its definition, and the window's fold takes one loop,
with one step that reads an image.

**Since `boxes/tilted-circle` (2026-12-24).** The window reads an image one
way, `stretches::StepRead::spanned`, in `latitude_window` and in the
rectangle's fold, at any kind; the fold still keeps its coordinate lines and
a second loop's refusal. `cover`'s side is `stretches::area_sense`, at every
image that states a rate. `topo::sphere_region` answers a neighbouring
question, whether a point lies in a sphere's face, in space and at the band:
it reads no loop's side, and can refuse, so it could not stand in for it.
