---
id: a-node-nearer-a-side-than-its-end-span-has-no-node-box
kind: issue
title: A node nearer the wall's side than its arcs' end spans has no node box, so a loop from it back to it refuses
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P3
cost: M
---


Filed by the `sectarms/spline-node-at-rest-osculating` lane (PR 9826).

## What

A 1 m sphere on `z = 0.505x² + 0.495y²` over `x` in `[−0.001, 0.199]`,
`y` in `[−0.1, 0.1]`: the node is a millimetre from the side `u = 0`,
0.005 of the chart. Two of its arcs run to that side and certify. The
other two are one loop from the node back to it, inside the wall, and
the pair refuses `Pinched` on `ssi_tube_transversality`
(`pair_section::spline_implicit::node_rows::a_nearly_osculating_node_against_a_side_refuses_at_a_bounded_cost`).

At ε 1e-9 the loop's first span at the node is 0.0045 of the chart long
in each direction. `ssi::node::node_box` must hold that span's hull, and
must lie inside the knot rectangle, so no box fits between the span and
the side and `certify::node_ends` claims neither end. The window that
holds the node then straddles at every rung, for `∇φ` is zero in it.

The span is that long because `ssi::ends::Ends::enter` stops settling
samples toward a node at `NODE_SETTLE_FLOOR`, about `√(εR)` from it, and
on a nearly osculating node that is millimetres. The grades
(`Ends::graded`) stop at the last sample's chord, so none shortens it.

## Done when

The loop is carried to its node, or the refusal names the node's side as
what stops it.

## Closed

2026-12-23, by PR 10021. With its reading of a chain's node ends the loop
is carried to its node where ε is 1e-8 or 1e-9 of the ball's radius, and
certifies at rest
(`node_rows::a_nearly_osculating_node_against_a_side_is_carried_to`, whose
pose is scaled so that each ε reads the same). At 1e-7 the loop's margin
is in band, which is not about the side. At 1e-10 its start was not placed
within ε; PR 10186 places it.
