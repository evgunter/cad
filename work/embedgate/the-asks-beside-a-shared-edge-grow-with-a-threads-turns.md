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

## Next

Trace where the time goes. First: whether a long edge is held against a long wall
by boxes before anything is measured, or every span against every span; and
whether one edge is asked again for each pair of faces that holds it. Then the
whole body's time at 1, 6 and 20 turns, and whether main pays any of it today.
