---
id: the-asks-beside-a-shared-edge-grow-with-a-threads-turns
kind: issue
title: The asks beside what two faces share take seconds for each turn of a thread, before any cell is read
status: open
opened: 2026-12-28
priority: P1
cost: M
refs: [a-thread-of-one-turn-is-refused-by-the-embedding-question, the-at-rest-gate-certifies-embedding]
---

**Blocks the landing of the at-rest gate** beside the threads row: with it on,
every finish asks this question, and a long thread then takes minutes to build.

## Finding

Before the walk reads any cell of two faces that share an edge or a vertex, each
part of either's boundary that is off what they share is asked its distance to
the other face (`clearance::part_distance::ask`). On a thread that time grows with
the turns, and no count of splits shows it.

An M6 x 1 rod nothing has cut, main of 2026-12-28 (`c497d3b204`), `f64`, ε 1e-9,
optimised, each pair of faces asked alone, three such runs at once, so the
seconds are loose:

| pair | 1 turn | 3 turns | 6 turns |
| --- | --- | --- | --- |
| a flat end against a wall, asks | 2.2 to 3.3 s | 7.3 to 9.5 s | 12.6 to 19.2 s |
| the same, splits | 0 | 0 | 0 |
| two walls that share a strut, asks | 3.9 to 8.2 s | 26 and 31 s (two of four pairs) | not run |

A round wire's one pair of walls takes 40 s of asks in one turn, and its flat ends
6 to 10 s against each wall.

So a flat end against a wall costs about 3 s for each turn. A rod has eight such
pairs.

**The whole body, once the walls are answered by their section**
(`topo::screw_faces`), on main of 2026-12-29 (`52ba99182e`), optimised, beside
other builds:

| body | turns | splits | seconds | of them in the asks |
| --- | --- | --- | --- | --- |
| rod | 1 | 0 | 13 | 12 |
| rod | 6 | 0 | 117 | 111 |
| rod | 20 | 0 | 836 | 819 |
| spring of square wire | 1 | 0 | 29 | 28 |
| spring of square wire | 6 | 0 | 241 | 232 |
| spring of square wire | 20 | 0 | 1,330 | 1,300 |

So the asks are all but a few per cent of what a thread costs, and from 6 turns to 20
the rod's grow by seven times and the spring's by six, where the turns grow by a
little over three. The 6 turns may have been slowed by what ran beside them, so
no power is read off this.

The walls' section does not change them: without it the same main spends 12 s in
the asks of the rod of one turn and 28 s in the spring's, before the walk.

## Next

Trace where the time goes. First: whether a long edge is held against a long wall
by boxes before anything is measured, or every span against every span; and
whether one edge is asked again for each pair of faces that holds it. Then
whether anything that main ships asks the question of such a body today.
