---
id: a-fate-cut-along-a-spline-edge-has-no-description-the-door-certifies
kind: issue
title: a fate cut along a spline edge hands the edge door a chart description with no image, which it refuses for a spline carrier in either sense
status: open
opened: 2026-12-24
priority: P2
cost: M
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

**No Boolean known reaches it.** The edge × face sweep refuses a spline
edge lying in the partner's face first, as `SplineCrossingUnsettled`. The
review ran 90 Booleans over five families (flush lofts, a loft against its
half, coaxial cross-bored drums, bored balls, two lofts wall to wall) with
a print in `along_spec`, and none arrived with a spline. So P2: whoever
lifts that refusal for an edge lying in a face meets this one next.

**Done when** a fate cut along a spline edge carries a description the door
certifies (on a plane the image is the control net's own coordinates, with
the same knots and weights), with a Boolean that cuts at one, run forward
and run back.
