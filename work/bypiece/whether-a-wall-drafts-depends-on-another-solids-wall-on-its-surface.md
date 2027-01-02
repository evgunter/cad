---
id: whether-a-wall-drafts-depends-on-another-solids-wall-on-its-surface
kind: issue
title: Whether a wall drafts depends on another solid's wall that shares its surface
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Finding

A draft groups the walls it was given by their surface record and turns each
group as one wall, whichever solids its faces are in
(`crates/topo/src/draft.rs`, `selection`). The neutral plane then has to cross
the heights that the group covers together (`turned`, `PivotMissesWall`). So
`draft(p ⊔ q)` can build where `draft(p)` refuses, and whether it does depends
on how the body was made:

- A block cut through by a slot over `z` 0.9 to 1.1 is two solids, whose walls
  at `x = 4` share a record. Drafted about `z = 1`, a plane in the slot, both
  walls turn.
- The same two solids built as two boxes refuse `PivotMissesWall`, as either
  half does alone. The planes `z = 0`, `0.5` and `1.5` part the two the same
  way.

No case is known the other way round, refused together and served alone.

A draft about a plane in a slot is one that people ask for, so refusing it for
the cut block is not the cure.

## Owed

Whether a wall drafts is asked of the wall alone. The likely cure is that a
wall which the neutral plane passes by can be drafted: its plane turns about
the line where the two planes meet, which the wall itself does not hold. Then
the two bodies answer alike, and the groups are of one solid.
