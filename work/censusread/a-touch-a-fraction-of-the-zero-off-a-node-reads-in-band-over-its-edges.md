---
id: a-touch-a-fraction-of-the-zero-off-a-node-reads-in-band-over-its-edges
kind: issue
title: A self-touch placed a fraction of the zero off a node reads in band over its edges' reach, so a union builds in one operand order alone
status: closed
opened: 2026-12-29
priority: P1
cost: M
closed: 2026-12-29
---

`crates/sweep/tests/rim_star_nodes.rs`,
`a_seam_near_a_node_beside_a_rim_answers_alike_in_either_order` (slow set), red
on main since PR 11081 (`d0ce4af3fa6`): a bore's mouth cut at `z = y/2`, joined
with a rod whose seam passes 0.3 zeros off a node. With the mouth first the union
builds and its census is clean. With the rod first it refuses
`BoundaryCrossesItselfUndecided { why: InBand }` at both nodes.

## Cause

The two bodies are one shape. Where two vertices are one point, the result keeps
the first operand's: with the mouth first that is the node, and with the rod
first the rod's seam vertex, 0.67 zeros off it. Since PR 11081 the gate reads one
solid's whole link at each recorded self-touch. `census::self_link_verdict` reads
the faces' tangent planes there over their edges' reach, up to 2.6 m. The two rods
have radius 1, so 0.67 zeros along them turns each plane by up to 0.67 zeros a
metre, and the section's edge stands 1.005 zeros off the other wall's plane
(`link::rest::first_order`): in band. At the node itself every such reading is
zero. The full census refused the body before PR 11081 too, so it was never
clean, only built.

Nothing overlaps: the two walls touch at the node, and each vertex is within the
zero band of it.

## What was done

A tangent cone that is in band over its edges' reach is read once more with its
curved edges drawn in to half the least radius its faces bend at, over which a
move of one zero along the faces parts their planes by no more than one zero
(`crates/topo/src/link/README.md`, "Read again near the point", which has the
argument). A straight edge that bounds the solid keeps its whole length.

## Siblings

Five cuts (the steep end, the mouth and the foot at `z = y/2` and at `z = 0`),
three operations, both orders, the seam ±0.1 to 0.7 zeros off the node. On main
the mouth's union with the rod first refuses from 0.2 zeros to where the pair
itself escalates (past 0.4), and no other cell does. With the change every cell
builds in both orders up to there.
