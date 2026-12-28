---
id: a-straight-rim-on-weights-that-move-both-ways-still-takes-the-second-order-rule
kind: issue
title: A straight rim of a trimmed wall whose weights move along v too is still integrated by the midpoint rule in the round's pieces
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Left by `a-trimmed-spline-walls-straight-rim-is-integrated-by-a-second-order-rule`
(LATHE), whose reading asks for weights constant along `v`
(`OuterRule::along`, `crates/geom-brep/src/props/quad/trimmed.rs`).

Where the weights move along `v` too, as on a loft between arcs of unlike
angles (the lily's leaf), the inner column is not a polynomial over a power
of the weight, but a column of quotients read by the composite inner rule.
So a straight rim there still takes the round's pieces at the midpoint
rule's order, times the inner rule's cells.

What could serve: the integrand `N(u, v)/w(u, v)³` over one `u` span by one
`v` span is as smooth as along a line, so a two-dimensional series with a certified
remainder, a panel at a time, would read the column under a rim once as
well. The rims' share of the remainder on such a wall is not measured.
