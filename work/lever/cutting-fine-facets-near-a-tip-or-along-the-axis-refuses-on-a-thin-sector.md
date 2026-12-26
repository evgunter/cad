---
id: cutting-fine-facets-near-a-tip-or-along-the-axis-refuses-on-a-thin-sector
kind: issue
title: Cutting fine facets near a tip or along the axis refuses on a thin sector
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found beside `a-body-refuses-where-two-of-its-faces-are-not-decided-to-lie-on-one-surface-or-two` (on main).

## The finding

At ε = 1e-6, on faceted cones 2 mm in radius and 5 mm tall:

- a split square to the axis refuses near the tip (`SliverSector`): at a tip
  radius of 0.2 mm with 60, 100 and 200 facets, and at 1 mm with 400;
- a split along the axis refuses at every one of them (`SliverSector` at 60
  facets, `SliverVertex` at 100 to 400). A cylinder and a countersink of 100
  facets refuse too.

The cone of 60 has no undecided neighbours, so neither is a consequence of
leaving such a pair two. A cut near a tip crosses facets that are a few ε
wide there. A cut along the axis passes a vertex a few ε off its plane,
since the facets' vertices do not lie on it.

Each is a typed refusal, and no wrong body is built. The row is here so that
the two are not read as a cost of that change, and so that whoever takes the
reading of sectors knows that ordinary imported shapes meet it.
