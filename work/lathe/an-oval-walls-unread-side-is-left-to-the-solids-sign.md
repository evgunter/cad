---
id: an-oval-walls-unread-side-is-left-to-the-solids-sign
kind: issue
title: Check 6 says nothing where it reads no side of an oval wall, and check 7 is trusted to refuse
status: open
opened: 2026-12-27
priority: P3
cost: M
---


`crates/topo/src/validate.rs`, tier 3's check 6: where neither the face's
region nor the quadrature lane reads which side of an oval wall its loops
encode, the check asks `spline_trim::chart_side`. `TrimChart::revolved` has no
chart for an elliptic cylinder, since how far a point of one stands from an
edge on it is not read there, so the answer is `ChartSideUnread::NoChart` and
no finding is raised. A round wall is read there, or refused. A torus is as
silent as the oval wall.

Check 7, the solid's sign, is what has to refuse such a body, since it
measures the same face. Read and not tested: no body is known that reaches
this arm with an oval wall. Found by the review of PR 10460.

**Closes when** `revolved` reads the kind (the stretch keeps which side of an
edge a point is on, and its distance needs `RoundWall`'s way back), or a row
shows check 7 refusing a body that comes here.
