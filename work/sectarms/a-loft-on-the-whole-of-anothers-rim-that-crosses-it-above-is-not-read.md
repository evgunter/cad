---
id: a-loft-on-the-whole-of-anothers-rim-that-crosses-it-above-is-not-read
kind: issue
title: Two lofts that stand on one square and cross above refuse at the crossings' reading
status: open
opened: 2026-12-29
priority: P1
cost: M
---

Two quadratic lofts on one square refuse every boolean where their walls
cross again higher up, ε 1e-9, both orders of union, intersect and subtract,
in 0.2 s:

```
SplineCrossingUnsettled { edge: 9v1, face: 3v1, why: Floor, .. }
```

Both are rectangles centred on the origin, `[−x, x] × [−y, y]` at height `z`:

| | `z = 0` | `z = 0.5` | top |
|---|---|---|---|
| A | 1 × 1 | 1.3 × 1.3 | 1 × 1 at `z = 1` |
| B | 1 × 1 | 1.1 × 1 | 1.3 × 1 at `z = 1.2` |

The refusal is of an edge against a wall, in the sweep, before any section is
read. It was the same before PR 11582 held the pair in the section table. Not
traced: which edge and face those are, and why the reading reaches its floor.

Split off [the lofts that share a stretch and cross
elsewhere](two-walls-that-share-a-side-and-cross-elsewhere-refuse-at-the-join.md).

**Done when** the six build, against volumes found from the two lofts' own
sections.
