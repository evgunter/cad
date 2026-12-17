---
id: a-datum-readers-reach-carries-terms-that-are-not-where-it-uses-the-turn
kind: issue
title: A datum's readers add every read line's distance and a split's or mirror's plane offset to the reach they hand every chart, though the turn is not used there
status: open
opened: 2026-12-01
priority: P3
cost: E
---


Found by review of the fix for
`a-datum-readers-reach-counts-the-datums-origin-twice`. Both terms come
from main and are carried over unchanged.

Two terms overstate the reach a datum's reader hands each chart. On the
pole side of the band (`Kε/arm`), an overstated reach narrows the band.

- A copy adds `lines(o)`, the farthest read line from the datum's
  origin, to the reach it hands every passed chart, including charts
  that did not come from that line (`crates/editor-core/src/eval/wire.rs`
  `fold_with`, the `lines` closure near line 1005 and its use near
  line 1104). The term belongs only to the chart of the datum a spin's
  axis reads.
- A split and a mirror add the plane's distance from the datum's origin
  (`distance_from(&tool_pose, about)` and `distance_from(&plane_pose, about)`,
  `eval/wire.rs` near lines 535 and 555) to the target's reach. A
  split's cut points are the target's own points, so for a split the
  target's reach about the origin bounds them. Whether a mirror needs
  the offset depends on where the reflection is decided; check it
  against a row.
