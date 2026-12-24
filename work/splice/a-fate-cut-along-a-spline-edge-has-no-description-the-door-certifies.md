---
id: a-fate-cut-along-a-spline-edge-has-no-description-the-door-certifies
kind: issue
title: a fate cut along a spline edge hands the edge door a chart description with no image, which it refuses for a spline carrier in either sense
status: closed
opened: 2026-12-24
priority: P1
cost: M
branch: sectarms/a-fitted-edge-lies-on-its-glued-face
pr: 10440
closed: 2026-12-24
---


Found by the review of PR 10227 (2026-12-23).

## Finding

`topo::boolean::fate::along_spec` restates a fate cut's kept edge on the
dropped face's surface. For every carrier but a line and an open circle it
hands on `EdgeCurve::restated_in_chart`'s spec: a chart description with no
image. The edge door derives that image for an ellipse and not for a
spline: `resolve_spec` (`crates/geom-brep/src/certify.rs`) answers
`CertifyError::Unimplemented` for a `Curve3::Nurbs` carrier under a chart
description whose image it would have to derive.

So a fate cut along a spline edge refuses, whichever way the edge runs.
Handed a rational quadratic lying in a brick's top face under
`EdgeDescriptionSpec::chart`, `Construct::mef` answers
`DescriptionUncertified { error: Unimplemented }` for the carrier forward
and for the carrier run back alike.

**A half of a cut loft against a brick flush with the cut reaches it.** Its
cut edges are splines lying inside the brick's face. The half less the
brick across the plane, and the half in common with the one on its own
side, both of which are the half itself, refuse
`Euler(DescriptionUncertified { error: Unimplemented })`: the row is
`a_cut_loft_unites_again::a_cut_half_against_a_brick_flush_with_its_cut`
(sweep). Its union with the brick on its own side refuses the same error
from the merge of the two coplanar faces (`OneRecordUncertified`), whose
re-chart (`attach.rs`, `recharted_onto`) restates an edge on a plane the
same way. That last was seen once, on a wavier loft, and has no row.

**Done when** a fate cut along a spline edge carries a description the door
certifies (on a plane the image is the control net's own coordinates, with
the same knots and weights), with a Boolean that cuts at one, run forward
and run back, and the merge's re-chart onto a plane reads the same one.

## Closed (SECTARMS, 2026-12-24)

The edge door derives the image of a spline on any analytic chart, forward or run back, and bounds the edge's distance from it over the whole span, as it bounds a stated image (`StatedChart`, `crates/geom-brep/src/certify.rs`). The fate cut and the merge's re-chart hand on the spec they always did. The row above now builds: the half less the brick across the cut, the half in common with the brick on its own side, and its union with that brick, which cuts nothing and re-charts at the merge (`a_cut_half_against_a_brick_flush_with_its_cut`). The door's own rows are `Stated::Derived` in `pcurve_cache/analytic_net_rows.rs`, and `a_spline_certifies_on_a_planes_chart_with_no_stated_image_run_either_way` in `tests/analytic_rung3_certificate.rs`.
