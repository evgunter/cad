---
id: a-touch-inside-a-curved-walls-edge-is-refused-and-never-asked-for
kind: issue
title: A ring resting beside the circle between its two walls, far from its corner, is refused, though the record of that circle's touch would admit it and is never asked for
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [a-line-touch-inside-a-wall-is-refused-and-its-record-is-never-asked-for]
---

Found by the review of PR 11319
(`a_ring_beside_the_circle_of_two_walls` on
`scalar/review-a-crest-beside-a-corner-on-record`). The refusal is in the safe
direction.

## What

A ring (0.5, 0.2) whose wall is two faces parted by a circle, leaning on a slab,
its lowest point 0 to 0.9·√(2rε) aside from that circle and a radian along it
from the circle's one corner. ε is 1e-9. With nothing on record the census
leaves both walls against the slab's top and the two solids `CensusUndecidable`,
and asks for no record. With the circle's touch with the top put on record by
hand (an edge-face record) the body is `Ok`.

## Fix

Where an edge's one lowest point is inside it and on the plane, and an
edge-face record of the touch would be confirmed, raise `UnrecordedContact` for
that record in place of the undecided pair. A row that puts on record what the
census asks for until it asks for no more, and is `Ok`. It is the same gap as
`a-line-touch-inside-a-wall-is-refused-and-its-record-is-never-asked-for` has
for two faces, and one change may answer both.
