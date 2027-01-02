---
id: a-cut-by-overlapping-pieces-refuses-its-face-divisions-in-one-order-of-six
kind: issue
title: A cut by three overlapping boxes refuses in one order of six: a face division names a cell an earlier row already names
status: open
opened: 2027-01-02
priority: P1
cost: M
---

## What a user meets

A cut by three plain boxes that overlap, as one tool. In lengths of one, from a
block [−1, 5]³:

| pose | a | b | c | refuses |
|---|---|---|---|---|
| 1 | [3, 4] × [1, 4] × [0, 2] | [0, 4] × [2, 3] × [0, 2] | [3, 4] × [0, 2] × [1, 4] | cab |
| 2 | [3, 4] × [1, 3] × [1, 3] | [3, 4] × [3, 4] × [1, 4] | [2, 3] × [2, 4] × [1, 3] | bac |

In that order it refuses `LineageRow { rows: FaceDivisions, defect: NotFresh }`,
a kernel defect by its own words. The five other orders build, with the right
volume and one count of faces, edges and vertices. A `Union` of the three builds
in all six. Found at `f563aab9b16`, ε 1e-9, among about 1,500 random
arrangements of three boxes: two more of them do the same.

P1: a refusal that calls itself a defect, on boxes, by the order of the parts.

## Why

`Through::restate` (`crates/topo/src/boolean/material.rs`) puts the divisions
that the tool's own union made before the cut's, in one list of (new face, face
it came from). The first is a key of the united material, and the second a key
of the tool. The list takes both for keys of one body, and the two bodies can
use one key for two faces. Pose 1, printed there:

    5v5 from 6v1, 6v1 from 12v1

The first row's `6v1` is the tool's face, and the second's the material's. So
the second mints a face that the list already names.

**A worse case, by reading and not seen.** The rows are in the order of their
keys. Had the two come the other way round, the list would take them, and a
reader that follows it (5v5 to 6v1 to 12v1) would end at the wrong face of the
tool. That would be a wrong name, with nothing said.

## Done when

Both poses build in all six orders, and no division of a fused tool is followed
through a key of the other body.
