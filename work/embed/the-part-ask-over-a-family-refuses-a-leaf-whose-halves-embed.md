---
id: the-part-ask-over-a-family-refuses-a-leaf-whose-halves-embed
kind: issue
title: The part ask over a family reads a stranger edge's distance to the other face down to zero, and refuses BandGap a leaf whose halves embed
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by the moving-corner re-measure (2026-12-23), section 6 of
`moving-corner-remeasure/README.md` on branch `embed/moving-corner-remeasure`:
the at-rest gate's ask, run at `Sym<Interval>` over the leaves `editor-core`'s
box tests drive, full budget, main @ `633d28b700`.

**The finding.** Eight of the 564 asks refuse `BandGap` after 18 to 123 splits, in
the part ask (`part_distance::ask`, `crates/topo/src/clearance/part_distance.rs`,
its `EngineRefusal::BandGap` return): an edge of one face that does not meet what
the two faces share (`NearPart { stranger, .. }`) has its distance to the other
face read `(0, x)` over the family, so not past the band.
- The tilted cut (`a_tilted_cut_is_read_through_the_door_interval`), leaf
  `[-0.2, 0]`: `3v1`/`12v3`, stranger `18v3`, read `(0, 0.91)`. Leaf
  `[-0.4, -0.2]`: `3v1`/`6v1`, stranger `23v1`, read `(0, 0.61)`.
- The same cut with a pocket (`a_tilted_cut_with_a_pocket_parts_nowhere`),
  leaves `[-0.1, 0]`, `[-0.15, -0.1]` (two bodies) and `[-0.2, -0.15]`.

**No member is that near.** Each leaf's two halves embed, and between them they hold
every member, so at each member the edge is past the band and the low end of 0 is
the family's reading alone. What in the reading loses it was not traced.

`the-rest-ask-at-box-scalars-needs-the-edge-read-correlated-with-the-other-faces-carrier`
is the same shape on the rest ask, which main does not wire; this is the part ask,
which it does.

## 2026-12-28: no fact of tier 3 holds this distance (EMBEDGATE)

The shared edge of two faces has the same trouble, and there tier 3 already holds
the number wanted: the edge's distance from its plane and the face's image of it
from the edge, both proved zero over the family (`injective`'s `Rests`). Here the
edge is not shared, so no check of tier 3 reads its distance to the other face.
What would earn its place is a mean-value form in the box's own parameters: the
distance at the box's middle, and its derivative over the box times the half
width. The derivative cancels where the edge and the face move together, which
the plain enclosure forgets. Not built or measured.
