---
id: a-partner-cones-trace-is-not-among-what-a-flat-corner-is-cut-clear-of
kind: issue
title: A flat corner is not cut clear of a partner cone's trace in it
status: open
opened: 2026-12-25
priority: P3
cost: E
---


A corner's divider is placed clear of the edges and the planes at its point
(`crates/topo/src/star/place.rs`, `Around`). A cone whose apex stands on the
corner's edge has no tangent plane there, and the one or two rulings where it
meets the corner's plane are not in the set. So a divider can stand a few ε
from one, where a side read of it is in band.

No pose is known to refuse for it. PR 10478's review set a cone's apex on a
prism's straight edge with the trace turned 0 to 30 ε off the middle of the
corner's gap: 324 operations, each refused earlier, on main as there.

What would close it: a pose that reaches the reading, and the trace's
directions in `Around` for it; or the reason that none can.
