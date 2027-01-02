---
id: an-overlap-corner-inside-a-spline-edge-is-unread
kind: issue
title: Whether two faces overlap at a corner inside a spline edge is not read: the half-plane there has no parameter
status: open
opened: 2026-12-26
priority: P2
---


The rest of `a-point-the-pre-pass-places-on-a-spline-boundary-edge-has-no-split-parameter`,
which gave the split its parameter.

`half_plane` (`crates/topo/src/boolean/overlap.rs`) reads the tangent of a
half-edge at a point inside its edge, at the parameter
`Curve3::param_near` gives, and refuses `OverlapUnread::UnplacedParameter`
on a spline, which has no parameter of a point in closed form.

It is asked at two places. Of the edge that the point was placed on, `place`
has the parameter in hand (`OnEdgeAt::near`) and drops it with the margin.
Of the walked face's own edge, the walk that chose the point knows where on
the edge it stands. Both are to say it, and nothing is to look for the point.

No witness was measured: two overlapping faces, one with a corner inside a
spline edge of the other.
