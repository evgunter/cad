---
id: two-walls-that-share-a-side-and-cross-elsewhere-refuse-at-the-join
kind: issue
title: Two spline walls that share a side and cross elsewhere refuse at the join: the shared side has no carrier
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Two lofts that stand on one another's rim along a stretch and whose walls
cross again higher up refuse every boolean. The section lists the shared side
as a component with no carrier (`NoCarrier::RowRegion`,
`crates/geom-brep/src/pair_section/spline_pair.rs`), and `PairSection::carry`
refuses the whole section where one component has none. So the crossing, whose
component has one, is not read either:

```
GermSectionUnbuilt { a_kind: Nurbs, b_kind: Nurbs, why: Carry(Unminted(RowRegion)), .. }
```

## The pose

Run at 1e-9, both orders of union, intersect and subtract, six refusals of
six, in under a second each. Both are quadratic lofts of rectangles centred
on the origin, `[−x, x] × [−y, y]` at height `z`:

| | `z = 0` | `z = 0.5` | top |
|---|---|---|---|
| A | 1 × 1 | 1.3 × 1.3 | 1 × 1 at `z = 1` |
| B | 1 × 0.6 | 1.1 × 0.7 | 1.3 × 0.6 at `z = 1.2` |

The walls `x = ±1` share B's bottom side, a stretch of A's, and cross above
it. With B first the refusal is the one above. With A first another of the
pair's faces is asked before it and refuses `PairTangency::Boundary`, which is
stop 4 of
[the crossing lofts](two-crossing-lofts-refuse-every-boolean.md): the stretch
ends at B's corners, inside A's side. So this row is read again once stop 4 is
lifted.

Before the pair was held by the section table the same six refused
`GermFrameUnsupported`, so none of them is lost.

The same A against a B of 1 × 2, 1.4 × 2 and 1.5 × 2 at `z = 0`, `0.5` and
`1`, whose walls share the stretch and never meet again, stops earlier: the
interior-loop guard cannot settle that no loop lies inside the two faces, and
refuses after 21 s (`CurvedPairUnsupported` or `FallbackExtentUnsupported`, by
the order). It answered so before the pair was held too.

A against a B of 1 × 1, 1.1 × 1 and 1.3 × 1 at `z = 0`, `0.5` and `1.2`, which
stand on one square, stops at the crossings' own reading:
`SplineCrossingUnsettled { edge: 9v1, face: 3v1, why: Floor }`, all six runs,
in 0.2 s, and before the pair was held too. Which edge and face those are, and
why the reading reaches its floor there, is not traced.

## What a cure has to say

A component with no carrier refuses the site that asks for it, by name, and
not the components beside it. The join must then be told which one a site is
on without the carrier of the one that has none.
