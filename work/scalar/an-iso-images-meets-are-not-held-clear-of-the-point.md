---
id: an-iso-images-meets-are-not-held-clear-of-the-point
kind: issue
title: The way from an iso image's end to its meet is not proved clear of the point a spline face's side is read at
status: open
opened: 2026-12-27
priority: P3
cost: M
---

`topo::spline_trim::side` counts a face's winding on the images of its edges,
since each stands within ε of its edge at every parameter. An iso image is
drawn from meet to meet of its line with its neighbours' (`image_pieces` in
`crates/topo/src/spline_trim.rs`, `Lift::joint_point`), and not between its own
ends. `Sheet::stands_clear` measures the carriers, the segments from them to
the vertices, and the segments that close a joint. It does not measure the way
from an image's own end to the meet, and the point read at may lie beside it.

## What bounds it

- **The way is ε at most.** Where a row meets a column, the joint's gap in each
  channel is the way from one image's end to the meet. `spline_gap_closes`
  (`crates/topo/src/pcurves/decision.rs`) holds each channel's gap within ε, in
  metres, when a body is made and at rest. Its second reading, against the
  fits' allowance, only names the refusal and passes nothing. A collapsed side's
  own channel is not held, and there every value is one point in space. So a
  meet is within 2ε of its carrier's end. PR 11873's review made bodies with
  such gaps: 0.9ε is made, and 1.1, 1.5 and 1.9ε refuse
  (`PcurveJointRead::Continuity`).
- **An edge is longer than K·ε** (`IntervalSpan::Forward`): 10ε at the default
  K, and over 2ε at any that is admitted.

## Measured

Loops of iso images stated by hand on a plane, by that review. The joint gap is
held to ε but in the second row. A point *could mislead* where the loop drawn
and the loop of the edges wind round it unlike.

| loops | how many | points that could mislead | read wrong |
|---|---|---|---|
| rectangles, edges of any length | 99,179 | 825 | 0 |
| the same, the gap not held | 6,729 | not given | 4 |
| rectangles, edges over 10ε | 22,364 | 0 | 0 |
| two blocks joined by a neck, edges over 10ε | 19,134 | 1 | 0 |
| the same necks, edges over 2.01ε | 18,850 | 6 | 0, and 2 refused as `NoOneRegion` |

**Not tried**: corridors like a comb, curved sheets, and loops that mix iso
images with fitted ones.

No wrong answer is known on a loop that a body can have, which is why the row
is P3 though `side`'s docs and `docs/DESIGN.md` disclose the gap.

## The other readers of a meet

`props::quad_lane` charges the way to it (`joint_defect`). Not looked at:
`clearance`, `chart_region`, `boolean::spline_known`, `spline_stops`,
`replace_face` and `mesh::trimmed`.

## What would close it

The likelier end is a proof that the side is right as it is read, from the ε at
a joint and the K·ε of an edge. The proof is about the side and not each
point, since a neck has points that the two loops wind round unlike.

Where that fails, the way has to be measured: from each image's own end to its
meet, as a segment that closes a joint is, at the cost of the sheet's Bézier
cells wherever the two differ.

**Done when** `side`'s docs prove that the way to a meet leaves the side as it
is read, or the reader holds the point clear of that way; and both *Not yet*
marks are gone.
