---
id: the-spline-arms-cover-is-a-second-chart-cover
kind: issue
title: The spline-face arm reads a closed chart across its seam by a cover of its own beside chart_cover
status: open
opened: 2026-12-26
priority: P2
---

Found by the review of PR 10909.

A closed chart's cover has one home, `crates/geom-brep/src/chart_cover.rs`
(`named_in_domain`, `windows_in_domain`, `chart_over`, `ChartOver::copies`).
The spline-face arm's walk (`crates/geom-brep/src/curve_face/spline_face.rs`)
spells it again in three places:

- `Turns` moves a coordinate by whole periods and splits a box at the seams;
- `Cover::over` splits a window at the seams and hulls a reading over its
  parts;
- `ClosedIn::closed` makes the net that holds one row for the two, with the
  first row where `chart_cover` takes their middle.

It also holds which channels close three times over (`ClosedIn`, `Turns` and
`Cover::domain`).

Two things differ on purpose, and the one home has to keep them: the walk needs
both sides' partials of the chart as it stands beside the closed net's, since
rows a gap apart bound no partials; and it reads a wall under unequal weights
as open, where `chart_over` refuses it
(`a-wall-closed-under-unequal-weights-refuses-at-its-seam`).

## Done when

The walk's boxes are read across a seam by `chart_cover`, and its module docs
name no third place.
