---
id: a-plane-that-only-reaches-a-lofts-widest-or-narrowest-station-refuses
kind: issue
title: A plane that only reaches a loft's widest or narrowest station refuses, by five names
status: closed
opened: 2026-12-24
closed: 2026-12-28
priority: P1
cost: H
---

An upright plane at exactly the largest or least half-width of a loft, split
at eps 1e-6, 1e-9 and 1e-12, the same answer at each. Stations are one apart;
the plane is x = c on a square loft, y = c on a round one, clear of its seams.
The twin is the same outline with analytic walls: a prism over it beside the
square loft, a full turn of it beside the round one (degree 2 has an arc
for the parabola). The twins ran at 1e-9 and 1e-6. The split "then" is of the
day this was opened, and "now" is of the reading below, run again at 1e-9.

| Loft | Plane | Split then | Split now | Twin |
| --- | --- | --- | --- | --- |
| round, degree 1, 1.4 1 1.4, and 1 1.4 1 1.4 1 | 1 | `SectionGermsUnordered { Singular }` | the same | refuses, `Join(OpenConicChord { Hyperbola })` |
| round, degree 1, 1 1.4 1, and 1 1.4 1 1.4 1 | 1.4 | `WallSection(Pinched)` | whole body on one side | whole body on one side |
| square, degree 1, 1 1.4 1.4 1 | 1.4 | `SliverSector`, margin 0 | whole body on one side | whole body on one side |
| round, degree 1, 1 1.4 1.4 1 | 1.4 | `SliverSector`, margin 0 | whole body on one side | whole body on one side |
| square, degree 2, 1.4 1 1.4, and 1 1.4 1 1.4 1 | 1 | `CrossingEscalated { Touch }` | `SliverSector`, margin 0 | refuses, `KnifeEdge` |
| round, degree 2, 1.4 1 1.4, and 1 1.4 1 1.4 1 | 1 | `CrossingEscalated { Touch }` | `SliverSector`, margin 0 | refuses, no torus arm |
| square, degree 2, 1 1.4 1 | 1.4 | `CrossingEscalated { Touch }` | whole body on one side | whole body on one side |
| round, degree 2, 1 1.4 1 | 1.4 | `CrossingEscalated { Touch }` | whole body on one side | refuses, no spindle arm |
| square and round, degree 2, 1 1.4 1.4 1 | 1.4 | `CrossingEscalated`, `Meter { CompositeRead::Posed }` | two halves | not run |

PR 12221, on a loft's corner edge that touches a plane, may move the two
degree-2 rows at 1 again.

The twins at the five-station lofts were run on the three-station outline
alone. What the table asks for is the plain touch: four of its rows have a
twin that answers "all on one side".

The first line has its own row,
`sectarms/a-plane-on-a-lofts-narrowest-ring-cannot-order-its-germs-by-bend`.

Neighbours: the degree-2 touches are
`sectarms/an-edge-that-touches-a-spline-face-or-a-spline-edge-that-touches-a-plane-refuses`;
the `SliverSector` pair holds a flat wall in the plane, as in
`sectarms/a-plane-that-holds-a-spline-edge-is-not-read-as-holding-it`; the
`Posed` pair is PR 10531's subject, not yet run there at 1.4.

**The widest station is built.** A body nowhere past the plane by more than the
band's zero is all on one side of it, and the split answers that before it
reads any touch (`census/stands_on/one_side.rs`): every line of the table at
1.4 whose loft does not run past it, at a corner edge, a ring edge, a line of a
wall, a point of one or a whole face, at the three eps, both ways the plane may
face, on a seam and off it. The degree-2 lofts with two stations beside each
other at 1.4, and the five-station ones, do run past 1.4 between the stations,
so they are cut.

**What is left has rows of its own.** The waists:
`sectarms/a-plane-on-a-lofts-narrowest-ring-cannot-order-its-germs-by-bend` and
`sectarms/a-plane-at-a-smooth-lofts-waist-refuses-by-three-names`. A real cut
whose section is one loop inside a wall:
`sectarms/a-section-loop-inside-a-spline-wall-is-not-cut`.
