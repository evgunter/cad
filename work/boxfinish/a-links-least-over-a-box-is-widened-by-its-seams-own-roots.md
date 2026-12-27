---
id: a-links-least-over-a-box-is-widened-by-its-seams-own-roots
kind: issue
title: A link's least over a box is widened by the roots of seams, rays that part one face's wedges
status: closed
opened: 2026-12-27
priority: P2
cost: E
closed: 2026-12-27
branch: boxfinish/a-seam-ties-nothing
pr: 11868
---


**Measured 2026-12-27** on main 86874631adc, in a probe that is not kept. A block `[-10, 0]³` turned about z by 3-4-5, and
the segment `(-0.1, -0.2, -9)` to `(-0.1, -0.2, -1)` turned with it, every coordinate given `± w`. `Link::lowest_on`
(`crates/topo/src/link.rs`) stands under the least of the members by:

| w | at the block's edge (`Link::on_edge`) | at its vertex (`Link::at_point`) |
|---|---|---|
| 1e-6 | 2.8e-4 | within 3e-6 |
| 1e-3 | 4.2 | within 3e-3 |

The edge's is the link that a gap of two edges reads.

**The cause.** A face at a link is held as wedges with rays between them, seams: at an edge its half-plane is cut
towards the face's other corners, and at a vertex too where the face has more than three. `lowest_on` tied every seam
with the planes and rays that it does not lie in. A seam is nowhere nearer than its own plane, so none of its ties is
ever the least, but over a box a tie with a wide place is read over all of it.

`lowest_on` tells the seams from the edges already (`seams`), for the bound on lost roots.

**Done when** the edge's reading in the table is as near as the vertex's, or the cause is shown to be another.

## Closed (2026-12-27)

The seams tie nothing (`ties` in `Link::lowest_on`), and a line ties once. Over 27 poses at four widths, at edge and
vertex links, the block as laid and turned, 432 readings: 127 stand nearer their members' least, none farther. The seven
that refused all answer, and 72 more derivatives have a bound. The table's edge reads 9.4e-6 at 1e-6 and 0.011 at 1e-3.
Row: `a_long_edge_beside_a_long_edge_keeps_its_least_and_its_derivative`, at both links.
