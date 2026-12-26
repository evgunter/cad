---
id: a-union-with-a-part-sunk-into-fine-facets-refuses-on-which-side-a-sector-enters
kind: issue
title: A union with a part sunk into fine facets refuses, since it cannot tell on which side of a facet a sector enters
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found beside `a-body-refuses-where-two-of-its-faces-are-not-decided-to-lie-on-one-surface-or-two` (on main).

## The finding

At ε = 1e-6, a block whose foot is sunk through the base of a faceted cone
or countersink refuses its union (`Escalated`, `SectorSide`,
`geom_brep::EntersRead::Enters`), where the facets are fine enough for one
facet's plane to stand within the band of the next one's corner:

| body | margin |
|---|---|
| countersink of 100 facets | 5.6ε |
| cone, radius 2 mm, height 5 mm, 200 facets | 7.3ε |
| the same, 400 facets | 3.6ε |

The same foot *seated* on the base builds on each. The cone of 100 facets
builds both.

The refusal is typed and no wrong body is built. The union asks on which
side of a facet a sector enters, where the two facets either side of the
edge are not decided to be two planes. What it needs is on which side of
the *material* it enters, and the edge's own wedge is decided.

Until neighbours not decided to be two could stay in a finished body, these
operands did not exist: each refused at its import.
