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
  their signed chart area (`signed_area`), at no band;
- `topo::clearance`'s `winds_nowhere`: whether a cone face's boundary
  winds, for whether it may hold the apex;
- `topo::cover`'s `cone_hull_may_miss_apex`: the same question, off the
  lift decided at the band;
- `topo::pcurves::decision`'s `face_above`: the side of a joint on a
  chart's singular set;
- `geom_brep::props::curved`'s `sphere_loop_side` and `pole_side`: the side
  the mass properties integrate over.

They read different records (the stored lift, a lift decided at the band,
the 3D edges) at different layers, so they may not all be one question.

**Beside it, in the window itself:**

- `cover::latitude_window` folds its loops' latitudes in a loop of its own
  beside `PeriodicChartWindow::step`: it reads an image by its box, of any
  kind and in pieces, where `step` takes harmonic images alone and keeps
  their coordinate lines.
- `PeriodicChartWindow::open_loop` abandons a second loop, and only test
  rows hand it one: `bounded_chart_window` hands the outer loop.

**Done when** each reader is folded into one reading or its question is
stated as its own at its definition, and the window's fold takes one loop,
with one step that reads an image.
