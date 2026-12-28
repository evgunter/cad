---
id: two-ellipse-edges-within-the-zero-share-phantom-area
kind: issue
title: Two 5:1 ellipse edges 0.9 epsilon apart, their faces on opposite sides, read as sharing area
status: open
opened: 2026-12-27
priority: P2
cost: M
---

**Found** by the review of PR 11811 (NOTE 1). It is the same with that PR's cure left out.

Two edges on 5:1 ellipses, the one scaled so that they stand 0.9 ε apart, with their faces on opposite sides. The strip between them is within the zero, so the faces share no area. `region_meeting` says that they do, in either order, in 3 of 17,492 drawn pairs at ε 1e-9. The pass reads a run, the carriers run along each other, and the corners answer.

**The error is towards area**, so it is no miss: a face is named for one that it only touches.

**The cause is not known.**

**The reproduction**: `faces E 41 150 0` of `probe/11811` (commit e2bf6aba29 on `review/a-cut-in-doubt`). The first of the three: radius 1, ratio 0.2, both arcs from 4.127257181443901 to 8.054952619831276.

**Done when** that pair reads as sharing no area, or refuses, and it is a row.
