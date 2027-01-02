---
id: a-rounded-corner-of-four-planes-is-placed-where-three-of-them-cross-metres-off
kind: issue
title: A corner of four planes, printed at 7 or 8 digits, is placed where three of them cross, up to metres off, and the file is told that it misses
status: open
opened: 2027-01-02
priority: P3
cost: M
---


Found by the second review of PR 11562, which did not cause it: main at
`c6438114eef` has the same fault. Read on draw `t9` 193 printed at 8 digits
(`review/PR-11562/vertex-1.53m/` on `importgate/review-two-bands`): "statements
miss each other by 1.53 m". The file is sound.

The vertex `#53` is a corner of four planes. Three of them share one line, and only
the fourth fixes the vertex along it. At 8 digits the three no longer share a line
exactly: one crosses the other two's at a sine of 7.8e-9, at the cone's apex where
all three have their printed origin, 1.53 m off.

- `topo::root_along` levers that sine by the edge's reach from the crossing that it
  has just computed, and not from the vertex, so it reads as a true crossing.
- `rooted` (`crates/step-import/src/build.rs`) returns the first definite root, in
  edge and then face order, and does not ask whether it stands near the printed
  vertex. The fourth plane is never asked.

A root past the file's band always refuses there, so no wrong body follows. Two
wedges of different angle stacked on one corner line show it with flat faces alone:
of ten such bodies at 7 and 8 digits, 20 files, 16 refuse at 1e-9 as a miss of about
0.4 to 26 m.

## Done when

The corner is placed by planes that cross there, or the refusal gives no distance
that the file's own statements do not have. Most of these files would then likely
still refuse, for how the rounded print misses the other planes' line.
