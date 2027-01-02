---
id: the-result-gate-reads-no-straight-edge-against-a-curve-that-runs-straight
kind: issue
title: The Boolean's result gate reads the wedges of two straight edges and of two curved ones, and not of a straight edge beside a curved edge that runs straight
status: open
opened: 2026-12-29
priority: P2
cost: E
---

Found by reading, while the gate for curved edges was built. No body is known to reach it.

`coincident_wedges_disjoint` (`crates/topo/src/boolean/ops.rs`) reads the material of every two of a result's
straight edges on one line, and of every two of its curved edges along one curve. An edge on a spline that runs
straight, beside a straight edge on the same line, is in neither list. If the join pairs their sheets as the
material does not, the result is built with the line's material counted twice, and tier 3 passes it. Where the
pair is recorded, the finish reads it (`census::confirm_edge_edge`).

## The same between two kinds of curve

Two curved edges on one curve whose carriers are of different kinds, a circle beside a spline that runs along
it, are asked, and are never read as one curve: `curve_pair::meet` reports a shared run only of two carriers of
one kind. They count as a meeting at points, neither an overlap nor unread. By reading; no body is known.

## Done when

The gate reads such pairs too, or a body is shown never to hold one. A loft's straight side beside a block's
edge is the pose to try.
