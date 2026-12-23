---
id: a-partner-slid-along-the-rims-tangent-at-its-node-refuses-on-the-tube
kind: issue
title: A partner slid 0.05 ε along the rim's tangent at the node refuses on the tube at 1e-9
status: open
opened: 2026-12-23
---


Found by a designer's probe on the tangent-end fork (2026-12-23), under the
rule that takes a spline wall's row within ε as the edge
(`sectarms/a-row-within-eps-is-the-edge`).

## What happens

A quarter rim is its spline wall's own row, tangent to the wall at one end
(`rim_rows.rs`). At ε 1e-9 the partner is moved rigidly by 0.05 ε along the
rim's tangent at that end, either way. Every point of the rim stays within
0.05 ε of the partner, and the certificate refuses on
`TransversalityTube`.

## Why (worked out, not traced)

The slide turns the partner's normal at the rim's end by the slide over the
rim's radius `R`. The wall's slope out of the partner grows along the rim
from zero at the node, at a rate `g` per metre, so the node moves by the
slide over `R·g`. On the fixture that is about twice the slide over the far
slope: 5 ε for a slide of 0.05 ε at a slope of 2e-2. `end_at_side`
(`crates/geom-brep/src/ssi/node.rs:557`) concedes a node to an end within ε
of it, so this end is read as no node's, and the angle at the edge's end
is then too small for the tube.

The node's distance from the end is itself a small quantity over a slope,
with no bound of order ε when the wall is shallow, as the exact curve's
distance from a row beside a node is.

## What would close it

A reading of a node end that does not compare the node's distance along
the chart with ε, or a ruling that such a pose refuses. The boundary
between the two is pinned today by
`a_rim_nearly_tangent_at_an_end_is_read_by_its_distance_from_the_node`.
