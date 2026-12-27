---
id: a-links-least-over-a-box-is-widened-by-its-seams-own-roots
kind: issue
title: A link's least over a box is widened by the roots of seams, rays that part one face's wedges
status: open
opened: 2026-12-27
priority: P2
cost: E
---


**Measured 2026-12-27** on main 86874631adc, in a probe that is not kept. A block `[-10, 0]³` turned about z by 3-4-5, and
the segment `(-0.1, -0.2, -9)` to `(-0.1, -0.2, -1)` turned with it, every coordinate given `± w`. `Link::lowest_on`
(`crates/topo/src/link.rs`) stands under the least of the members by:

| w | at the block's edge (`Link::on_edge`) | at its vertex (`Link::at_point`) |
|---|---|---|
| 1e-6 | 2.8e-4 | within 3e-6 |
| 1e-3 | 4.2 | within 3e-3 |

The edge's is the link that a gap of two edges reads.

**Likely cause, by reading.** An edge's faces are half-planes, each held as two wedges with a ray between them, a seam.
`lowest_on` ties every seam with the planes and rays that it does not lie in. A seam is nowhere nearer than its own
plane, so none of its roots is ever the least, but over a box a root with a wide place is read over all of it. A
vertex's faces here are one wedge each and have none. Not tried: leaving the seams out of the ties.

`lowest_on` tells the seams from the edges already (`seams`), for the bound on lost roots.

**Done when** the edge's reading in the table is as near as the vertex's, or the cause is shown to be another.
