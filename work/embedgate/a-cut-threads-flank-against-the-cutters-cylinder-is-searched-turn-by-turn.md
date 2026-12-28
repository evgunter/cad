---
id: a-cut-threads-flank-against-the-cutters-cylinder-is-searched-turn-by-turn
kind: issue
title: A cut thread's flank against the cylinder that cut it is searched turn by turn, about 5,000 splits a turn, so a long bored thread is refused
status: open
opened: 2026-12-28
priority: P1
cost: M
refs: [a-thread-of-one-turn-is-refused-by-the-embedding-question, the-at-rest-gate-certifies-embedding]
---

**Blocks the landing of the at-rest gate** beside the threads row, for a long
thread that a cylinder has turned down or bored.

## Finding

Measured on main of 2026-12-28 (`c497d3b204`), `f64`, ε 1e-9, optimised, 16,384 cell
pairs, each pair of faces asked alone without the faces' own selves, three runs
at once, so the seconds are loose. The thread is M6 x 1 and the cylinder's radius
2.7 mm, between its root and its crest. Two flanks each, against the cylinder:

| body | 1 turn | 3 turns | 6 turns |
| --- | --- | --- | --- |
| turned down, splits | 1,328 and 1,282 | 2,885 and 2,798 | 5,300 and 5,030 |
| turned down, seconds | 18 and 17 | 50 and 74 | 142 and 126 |
| bored, splits | 5,116 and 5,012 | 14,791 and 14,490 | both out of the 16,384 |
| bored, seconds | 33 and 37 | 113 and 105 | 127 and 152 |

All that ended are embedded. A bored thread takes about 5,000 splits a turn, so the
gate's 65,536 pairs are spent at about 13 turns, by extension: no longer one was
run.

## Why the section does not answer it yet

`topo::screw_faces` answers two walls of one screw. A cylinder about the axis is
one too, of a line along it. But the flank's own curve crosses that line at the
rim, and the face stops there only because it was cut: "they meet" has to be read
within the trims, which that reading does not do.

## Next

The rim is a column of the wall's chart, all of it at one place of the section.
Up to that place the section stands on one side of the cylinder's radius, and
its angle to the cylinder there is read already
(`geom::surfaces::screw_fit::ScrewNet::along_column`). So the face's own part of
the section, from its trim's columns, may be asked as the whole curve is now.
