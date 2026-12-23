---
id: a-ring-that-crosses-its-outer-loop-on-an-ellipse-or-spline-side-passes-tier-3
kind: issue
title: "`ring_side` reads a ring's nesting at its vertices, and the crossing check skips ellipse, spiric and spline sides, so a ring that crosses its outer loop on one passes tier 3"
status: open
opened: 2026-12-23
priority: P1
cost: M
---

Found by the reviewer of PR 10130, 2026-12-23. Run on that PR's head,
which does not touch `crates/topo/src/validate.rs`.

`ring_side` places a ring in its outer loop by the ring's vertices. The
contact arms that would find the two loops crossing skip every edge on an
ellipse, a spiric or a spline ("the recorded residue: Ellipse, Spiric and
Nurbs carriers"). So nothing tells a ring that crosses from one that is
nested.

**The pose**, on a hand-built lamina, at ε 1e-6, 1e-9 and 1e-12: the
plane z = 0.4·x and the unit cylinder about z. The outer loop is the
triangle with corners at radius 1.2, at 0°, 120° and 240°. The ring is
three arcs of the plane's ellipse on the cylinder, between the points at
radius 1 on the same angles. Every vertex of the ring is inside the
triangle, and each arc bows out through one of its sides.
`tier3_local_checks` returns the same twelve words as for an outer loop
at radius 3, which is right.

**Not shown:** that a closed solid with such a face passes `finish` or
`validate_geometric`. The hole's wall would cross the outer walls there,
and the contact census may find that. No modelling verb is known to make
such a face, and STEP import was not tried. If a closed solid passes,
this is a P0.

`an_ellipse_bearing_outer_loop_is_decided_both_ways` says that no
crossing is assumed on such a loop. The closed item
`work/topo/tier3-accepts-a-ring-outside-its-outer-loop.md` covers nesting
and not this.

## Done when

A ring's crossing with its outer loop is decided on every carrier, or the
face refuses, typed, where it can't be.
