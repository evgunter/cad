---
id: a-curved-carrier-in-chart-or-scaffold-form-on-a-spline-chart-has-no-witness-row
kind: issue
title: No test mints a curved non-circle carrier described as another chart's image or a scaffold on a spline chart
status: open
opened: 2026-12-09
priority: P3
cost: M
refs: [an-ellipse-stated-as-another-charts-image-on-a-spline-chart-takes-no-general-lane]
---

Split off `an-ellipse-stated-as-another-charts-image-on-a-spline-chart-takes-no-general-lane`
when its routing change landed on `pcert/ellipse-any-form-general-lane`
without the witness row it asked for. That lane had no local compiler
and could not build the fixture blind.

## What

`topo::pcurves` `nurbs_iso_derive` (`crates/topo/src/pcurves/mint.rs`)
now sends a curved carrier other than a circle in `Chart` form (naming
another chart, with an image that is not an `IsoLine`) or `Scaffold` form
to the same arm as `Intersection` and `OnPair`. That arm is
`iso_schedule`, which ends in the `general` closure. No test reaches
that arm through those two forms, so nothing would catch it if the
catch-all `IsoUnsupported` refusal came back for them.

## What the row is

An ellipse arc on a spline wall, described as the image in another
chart (a plane cap's, or a second key carrying the same net), mints a
`General` row on the wall's face, and tier 3 re-certifies it. The hard
part is the body:
- the edge needs a curved carrier whose description names a chart other
  than its face's own;
- the describing door has to accept it (`set_edge_curve` with
  `EdgeDescriptionSpec::chart(other)`);
- a surface swap must not strand the lamina's other edges.

`crates/topo/tests/an_off_iso_straight_edge_takes_its_general_row.rs`
and `crates/topo/tests/stated_general_image_mint.rs` are the nearest
fixtures. In both, the two faces share one chart key, so every
description there names the face's own chart.
