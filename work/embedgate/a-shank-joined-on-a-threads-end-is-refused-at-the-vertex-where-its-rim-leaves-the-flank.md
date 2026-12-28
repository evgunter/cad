---
id: a-shank-joined-on-a-threads-end-is-refused-at-the-vertex-where-its-rim-leaves-the-flank
kind: issue
title: A plain shank joined on a thread's end is refused at a vertex that it shares with a flank, at any number of turns
status: open
opened: 2026-12-28
priority: P1
cost: M
refs: [a-thread-of-one-turn-is-refused-by-the-embedding-question, the-at-rest-gate-certifies-embedding]
---

**Blocks the landing of the at-rest gate** beside the threads row: a bolt's plain
shank is such a body.

## Finding

The union of an M6 x 1 thread and a bar of radius 2.7 mm, between the root and the
crest, on its end (`screw_walls_turned_and_bored`'s `joined`). Measured on main of
2026-12-28 (`c497d3b204`), `f64`, ε 1e-9, 16,384 cell pairs, each pair of faces asked
alone without the faces' own selves. Two pairs are refused, each a flank and one
half of the shank's wall: `Uncertified`, arm `Departure`, at the one vertex that they
share.

| pair | 1 turn | 3 turns | 6 turns |
| --- | --- | --- | --- |
| `3v1` and `1v3`, at vertex `15v1`, splits | 7,825 | 6,761 | 6,606 |
| `5v1` and `10v1`, at vertex `16v1`, splits | 7,881 | 6,846 | 6,685 |

It does not grow with the turns, so the walls' length is not the cause. The same
body's other pairs of a wall and the shank are embedded, in 27 splits at most.

## Next

Not traced: which reading the cells at the vertex lack. The flank ends in the
square plane where the shank's rim starts, so the two faces leave the vertex to
either side of that plane, and by heights alone they meet in the plane at most
(`geom_brep::screw_stand::screw_parts` says that of a wall and a face).
