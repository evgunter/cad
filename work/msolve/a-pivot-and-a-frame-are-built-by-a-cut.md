---
id: a-pivot-and-a-frame-are-built-by-a-cut
kind: unit
title: A pivot built from a plane and an axis, and a frame built from a flag and a plane
status: parked
opened: 2026-12-24
priority: P1
cost: M
blocked_on: [flag-and-pivot-pose-kinds]
---


## What

`[variables.poses]`: a finer pose is built from a coarser one and one
more pose, the first held whole and the second read only for what the
first leaves open. The flag from two planes is in
`flag-and-pivot-pose-kinds`. This unit adds the rest of the ladder.

| held | cut by | gives | the mate leaves |
|---|---|---|---|
| plane | axis | a pivot: the plane's normal, through the crossing point | a spin |
| axis | plane | a pivot: the axis, with the crossing point on it | a spin |
| flag | plane | a frame: its origin where the line crosses, z the flag's normal, x along its line | nothing |

A cut refuses, with a margin, where the two do not cross (an axis lying
along the plane, a line parallel to it).

## Also

- **Which finer pose two reads on one body determine, or none, is one
  kernel function**, beside `mate_implies`. Today the viewer holds that
  table by hand (`crates/viewer/src/one_mate.rs`), so the Python facade
  cannot read it.
- The `Overconstrained` refusal names the finer mate where there is one
  (`an-overconstrained-refusal-says-what-each-mate-fixes-and-names-the-one-mate`
  reads the same function).
- `PoseDef::Meet`, the axis that two planes meet in, is a flag's line.
  Whether it retires into a role of the flag is this unit's to decide.

## Rows

- Three pairs of faces place a block in a corner, with no value left.
- The same where the block's edges are rounded, so no picked face shares
  an edge with another.
- A drafted side lands along the line and refuses nothing.
